//! The Right Dock and its Palette panel (the redesign's M3, T5): shown
//! and folded by Tools › Palettes, View › Right Dock, their keys, its fold
//! button and its strip; the palette and the Preview panel, each on its
//! tab, laid out inside it at every width; F6 through the docks; settings and
//! records of the palettes' pane read; the plugins' pane; the palettes'
//! lists' own scroll places. And (T6) the dock following the active
//! docked editor: drawn beside an area's tab or the placeholder, not at
//! all beside any other tab, a floating window leaving it as it is;
//! Tools › Palettes beside a tab that brings none; nothing of it left the
//! frame after it goes. (The Preview panel itself: `preview_panel.rs`.)

use crate::common::*;
use mg_module::palette::BlueprintKind;

/// The sample module with the game's data, opened, at `width` by 800.
fn dock_harness(name: &str, width: f32) -> Option<Harness<'static, Moonglow>> {
    let root = mg_testkit::nwn_root()?;
    let dir = mg_testkit::scratch_dir(name);
    let path = sample_module(&dir);
    let mut app = game_app(&root, None);
    app.open_module(&path);
    let mut h = harness(app, width, 800.0);
    settle(&mut h);
    Some(h)
}

/// The Right Dock folded or not: what the settings say, and what is
/// drawn (its fold button, or its strip's Palette button and the button
/// that unfolds it).
fn folded(h: &Harness<'_, Moonglow>) -> bool {
    let folded = h.state().settings.hide_palettes;
    if folded {
        assert!(h.query_by_label("Fold the Right Dock").is_none());
        h.get_by_label("Show the Right Dock");
        h.get_by_label("Right Dock").get_by_label("Palette");
        assert!(palette_types(h).is_none(), "the palette not drawn");
    } else {
        h.get_by_label("Fold the Right Dock");
        palette_types(h).expect("the palette's types");
        assert!(palette_shown(h.state()));
    }
    folded
}

/// The palette list's first row in sight: its name (the rows under the
/// palette's header, 140 points down the dock).
fn top_label(h: &Harness<'_, Moonglow>) -> String {
    top_node(h).and_then(|(_, label)| label).unwrap_or_default()
}

/// The palette list's first row in sight: where it is.
fn top_row(h: &Harness<'_, Moonglow>) -> egui::Rect {
    top_node(h).map_or(egui::Rect::NOTHING, |(rect, _)| rect)
}

fn top_node(h: &Harness<'_, Moonglow>) -> Option<(egui::Rect, Option<String>)> {
    let dock = right_dock_rect(h);
    // (Under the header, and under the Filter row where it is drawn: every
    // blueprint palette offers the built-in Source grouping.)
    let filter = (h.query_all_by(|n| n.label().is_some_and(|l| l.starts_with("Filter"))))
        .filter(|n| dock.contains(n.rect().center()))
        .map(|n| n.rect().bottom())
        .fold(f32::MIN, f32::max);
    let list_top = (dock.top() + 140.0).max(filter);
    h.query_all_by(|n| n.role() == egui::accesskit::Role::Button)
        .filter(|n| dock.contains(n.rect().center()) && n.rect().top() > list_top)
        .min_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .map(|n| (n.rect(), n.accesskit_node().label()))
}

/// Clicks the palette's Expand All (not the Module panel's).
fn expand_all_in_the_dock(h: &mut Harness<'_, Moonglow>) {
    let dock = right_dock_rect(h);
    let button = h.get_all_by_label("Expand All").find(|n| dock.contains(n.rect().center()));
    button.expect("the palette's Expand All").click();
    settle(h);
}

/// Tools › Palettes shows the Right Dock unfolded on the Palette panel,
/// folded or not (asked again, it stays); View › Right Dock and its key
/// (Ctrl+Alt+2, the palettes' as before: the command keeps its id) fold
/// and unfold it, the row ticked while it is shown; the strip's Palette
/// button unfolds it.
#[test]
fn tools_palettes_and_view_right_dock_show_and_fold_it() {
    let Some(mut h) = dock_harness("ui-right-dock-commands", 1400.0) else { return };
    assert!(!folded(&h), "shown with the module");
    let ticked = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("View").click();
        h.run();
        let row = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.role() == egui::accesskit::Role::CheckBox
                && n.label().as_deref() == Some("Right Dock")
        };
        let node = h.get(egui_kittest::kittest::by().predicate(row));
        let on = node.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True);
        h.key_press(egui::Key::Escape);
        settle(h);
        on
    };
    assert!(ticked(&mut h), "ticked while shown");
    // View › Right Dock folds it, and shows it again.
    menu_command(&mut h, "View", "Right Dock");
    settle(&mut h);
    assert!(folded(&h));
    assert!(!ticked(&mut h), "not ticked folded");
    menu_command(&mut h, "View", "Right Dock");
    settle(&mut h);
    assert!(!folded(&h));
    // Its key.
    let keys = egui::Modifiers::COMMAND | egui::Modifiers::ALT;
    h.key_press_modifiers(keys, egui::Key::Num2);
    settle(&mut h);
    assert!(folded(&h));
    // The strip's Palette button unfolds it on the Palette panel.
    h.get_by_label("Right Dock").get_by_label("Palette").click();
    settle(&mut h);
    assert!(!folded(&h));
    h.key_press_modifiers(keys, egui::Key::Num2);
    settle(&mut h);
    assert!(folded(&h));
    // Tools › Palettes: unfolded, and asked again it stays so.
    for _ in 0..2 {
        menu_command(&mut h, "Tools", "Palettes");
        settle(&mut h);
        assert!(!folded(&h));
    }
    // (Quick Open finds the row by the dock's name.)
    assert!(
        mg_ui::commands::Id::all().into_iter().any(|id| id.name() == "Right Dock"),
        "View's row named Right Dock"
    );
}

/// With no module open there is no Right Dock (the palettes came with a
/// module), and View › Right Dock is grayed; Tools › Palettes shows it on
/// the game's standard palettes all the same (as it opened the palettes'
/// pane beside the start page before), and from then on View's row and
/// its key fold and unfold it.
#[test]
fn without_a_module_tools_palettes_shows_the_standard_palettes() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let mut h = harness(game_app(&root, None), 1400.0, 800.0);
    settle(&mut h);
    assert!(h.query_by_label("Right Dock").is_none(), "no Right Dock without a module");
    assert!(h.query_by_label("Fold the Right Dock").is_none());
    let row = |h: &Harness<'_, Moonglow>| menu_row(h, "Right Dock");
    h.get_by_label("View").click();
    h.run();
    assert!(row(&h).is_some());
    let grayed = h.get_by_label("Right Dock").accesskit_node().is_disabled();
    assert!(grayed, "View › Right Dock grayed with no panel to show");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    menu_command(&mut h, "Tools", "Palettes");
    settle(&mut h);
    assert!(!folded(&h));
    // The standard placeables (the custom palette is a module's).
    h.state_mut().palette.tiles = false;
    h.state_mut().palette.kind = BlueprintKind::Placeable;
    settle(&mut h);
    h.get_by_label_contains("items");
    let keys = egui::Modifiers::COMMAND | egui::Modifiers::ALT;
    h.key_press_modifiers(keys, egui::Key::Num2);
    settle(&mut h);
    assert!(folded(&h), "its key folds it");
    menu_command(&mut h, "View", "Right Dock");
    settle(&mut h);
    assert!(!folded(&h), "View's row unfolds it");
}

/// What is drawn in and over the Right Dock, as the accessibility tree
/// has it: the dock's own nodes are those under its panel (the pane over
/// its tab bar, `Right Dock`), wherever they are drawn; the others are
/// every node elsewhere in the tree.
struct DockNodes {
    /// The dock's nodes: their names, rects, and egui ids.
    own: Vec<(String, egui::Rect, u64)>,
    /// The other nodes (not those holding the dock's panel: the window's,
    /// the layout's), their names, rects and egui ids.
    others: Vec<(String, egui::Rect, u64)>,
    /// The egui ids of the dock's panel and of every node under it, with
    /// a rect or not (its layouts).
    ids: std::collections::HashSet<u64>,
}

fn dock_nodes(h: &Harness<'_, Moonglow>) -> DockNodes {
    use egui_kittest::kittest::AccessKitNode;
    let rect = |n: &AccessKitNode<'_>| {
        n.bounding_box().map(|b| {
            let ppp = h.ctx.pixels_per_point() as f64;
            egui::Rect::from_min_max(
                egui::pos2((b.x0 / ppp) as f32, (b.y0 / ppp) as f32),
                egui::pos2((b.x1 / ppp) as f32, (b.y1 / ppp) as f32),
            )
        })
    };
    let name = |n: &AccessKitNode<'_>| {
        format!("{:?} {:?}", n.role(), n.label().or_else(|| n.value()).unwrap_or_default())
    };
    // The path down to the dock's tab bar.
    fn find<'t>(
        n: AccessKitNode<'t>,
        path: &mut Vec<AccessKitNode<'t>>,
        out: &mut Option<Vec<AccessKitNode<'t>>>,
    ) {
        let tabs = n.label().as_deref() == Some(mg_ui::RIGHT_DOCK)
            && matches!(n.role(), egui::accesskit::Role::Group | egui::accesskit::Role::TabList);
        path.push(n);
        if tabs && out.is_none() {
            *out = Some(path.clone());
        }
        for k in n.children() {
            find(k, path, out);
        }
        path.pop();
    }
    let mut path = Vec::new();
    let mut above = None;
    find(h.root().accesskit_node(), &mut path, &mut above);
    let above = above.expect("the Right Dock's tab bar");
    // (The dock's panel is a pane: `shell::dock_pane`.)
    let panel = *(above.iter().rev())
        .find(|n| n.role() == egui::accesskit::Role::Pane)
        .expect("the Right Dock's panel in the tree");
    let key = |n: &AccessKitNode<'_>| n.locate().0.0;
    let holders: Vec<u64> = above.iter().take_while(|n| key(n) != key(&panel)).map(&key).collect();
    let mut own = Vec::new();
    let mut others = Vec::new();
    let mut ids = std::collections::HashSet::new();
    fn walk<'t>(
        n: AccessKitNode<'t>,
        inside: bool,
        panel: u64,
        each: &mut dyn FnMut(AccessKitNode<'t>, bool),
    ) {
        let inside = inside || n.locate().0.0 == panel;
        each(n, inside);
        for k in n.children() {
            walk(k, inside, panel, each);
        }
    }
    walk(h.root().accesskit_node(), false, key(&panel), &mut |n, inside| {
        if inside {
            ids.insert(key(&n));
        }
        let Some(r) = rect(&n) else { return };
        // (The kit's named groups and tab lists hold widgets, and are none.)
        let container =
            matches!(n.role(), egui::accesskit::Role::Group | egui::accesskit::Role::TabList);
        if container || key(&n) == key(&panel) || holders.contains(&key(&n)) {
            return;
        }
        if inside {
            own.push((name(&n), r, key(&n)));
        } else {
            others.push((name(&n), r, key(&n)));
        }
    });
    DockNodes { own, others, ids }
}

/// What is wrong in and over the Right Dock: a node of the dock's outside
/// it (left or right of it, or above it: the lists are at their tops,
/// and rows below the dock's foot are the lists' scrolled out of sight),
/// or over its fold button (the Preview panel's among them: its body is
/// drawn under the dock's pane); another node reaching into the dock (but
/// the fold button, beside its edge); two of its named widgets over each
/// other (their visible rects, clipped by their scroll areas,
/// overlapping by more than a quarter of the smaller, in any layers). `at`
/// names the case. The dock's nodes are counted into `seen`.
fn dock_wrong(h: &Harness<'_, Moonglow>, at: &str, seen: &mut usize) -> Vec<String> {
    let dock = right_dock_rect(h);
    let fold = h.get_by_label("Fold the Right Dock").rect();
    let DockNodes { own, others, ids: mine } = dock_nodes(h);
    let mut wrong = Vec::new();
    for (name, r, _) in &own {
        *seen += 1;
        let past = r.left() < dock.left() - 0.5
            || r.right() > dock.right() + 0.5
            || r.top() < dock.top() - 0.5;
        if past {
            wrong.push(format!("{at}: {name} at {r:?}, past {dock:?}"));
        }
        // (The fold button is the dock's own, at its tab bar's end since
        // M3 T14's review: nothing else of the dock under it.)
        let is_fold = name.contains("Fold the Right Dock");
        if !is_fold && r.intersects(fold) && r.intersect(fold).area() > 1.0 {
            wrong.push(format!("{at}: {name} at {r:?}, under the fold button {fold:?}"));
        }
    }
    // Anything drawn across the dock's edges (where it is in sight: its
    // rect clipped, as egui records it for the frame): another widget
    // reaching into it, or one of the dock's own reaching out of it (its
    // layouts, which have no node of their own, too). But the dock's
    // edge, which it is resized by, its fold button beside it, and what
    // holds the whole dock (the window's layouts).
    let inner = dock.shrink(1.0);
    let edge = mg_ui::panel_id(&h.ctx, "right-dock").with("__resize").value();
    // (And its seam over the editor area's widgets beside it, M5's W8.)
    let seam = egui::Id::unique("right-dock-edge").with("seam").value();
    let names: std::collections::HashMap<u64, &String> = (others.iter())
        .map(|(name, _, id)| (*id, name))
        .chain(own.iter().map(|(name, _, id)| (*id, name)))
        .collect();
    h.ctx.viewport(|v| {
        for (_, widgets) in v.prev_pass.widgets.layers() {
            for w in widgets {
                let r = w.interact_rect;
                let id = w.id.value();
                let across = r.intersects(inner) && !dock.expand(0.5).contains_rect(r);
                let beside = fold.expand(0.5).contains_rect(r);
                let edges = id == edge || id == seam;
                if across && !beside && !edges && !r.contains_rect(inner) && r.area() > 1.0 {
                    let mut name = names.get(&id).map_or("a widget".to_string(), |n| n.to_string());
                    if mine.contains(&id) {
                        name = format!("the dock's {name}");
                    }
                    wrong.push(format!("{at}: {name} at {r:?}, across the dock's edge {dock:?}"));
                }
            }
        }
    });
    // (Named widgets: the dock's leaves with a name; not a gallery's grid,
    // a list of the cells drawn in it, which egui gives it beside it.)
    let ids: std::collections::HashMap<u64, &String> = own
        .iter()
        .filter(|(name, _, _)| !name.ends_with("\"\"") && !name.starts_with("List "))
        .map(|(name, _, id)| (*id, name))
        .collect();
    h.ctx.viewport(|v| {
        let shown: Vec<(egui::Rect, &String)> = (v.prev_pass.widgets.layers())
            .flat_map(|(_, widgets)| widgets.iter())
            .filter(|w| w.interact_rect.area() > 1.0)
            .filter_map(|w| Some((w.interact_rect, *ids.get(&w.id.value())?)))
            .collect();
        for (i, (a, name_a)) in shown.iter().enumerate() {
            for (b, name_b) in &shown[i + 1..] {
                let both = a.intersect(*b);
                if both.is_positive() && both.area() > 0.25 * a.area().min(b.area()) {
                    wrong.push(format!("{at}: {name_a} {a:?} over {name_b} {b:?}"));
                }
            }
        }
    });
    wrong
}

/// A type of palette the sweeps show.
#[derive(Debug, Clone, Copy)]
enum Kind {
    Tiles,
    /// A blueprint type, in the Gallery or not.
    Blueprint(BlueprintKind, bool),
    Prefabs,
    Lights,
    Start,
}

/// Every type of palette: the tiles' (an area open), each blueprint
/// type's, in the Gallery too where the type has pictures, prefabs,
/// lights and the start location.
fn every_kind() -> Vec<Kind> {
    use BlueprintKind as K;
    let mut kinds = vec![Kind::Tiles];
    kinds.extend(BlueprintKind::ALL.map(|k| Kind::Blueprint(k, false)));
    let pictured = [K::Creature, K::Door, K::Item, K::Placeable, K::Waypoint];
    kinds.extend(pictured.map(|k| Kind::Blueprint(k, true)));
    kinds.extend([Kind::Prefabs, Kind::Lights, Kind::Start]);
    kinds
}

/// The blueprint the Preview panel shows after the palette of `kind` in
/// the sweeps: none beside the tiles (the panel's words), a creature (its
/// fields and its model under its toolbar), an item (its icon too), a
/// placeable, a waypoint (its fields alone).
fn previewed(kind: Kind) -> Option<ResKey> {
    use BlueprintKind as K;
    let (name, t) = match kind {
        Kind::Tiles => return None,
        Kind::Blueprint(K::Creature, _) | Kind::Prefabs => ("nw_bandit001", ResType::UTC),
        Kind::Blueprint(K::Item, _) | Kind::Lights => ("nw_wswls001", ResType::UTI),
        Kind::Blueprint(K::Placeable, _) | Kind::Start => ("plc_chest1", ResType::UTP),
        Kind::Blueprint(..) => ("nw_waypoint001", ResType::UTW),
    };
    ResKey::parse(name, t)
}

/// Shows the palette of `kind`, its categories all open where it has
/// them (rows to look at), a blueprint chosen for the Preview
/// ([`previewed`]), and then the tab `front` in front.
fn show_kind(h: &mut Harness<'_, Moonglow>, kind: Kind, front: mg_ui::Panel) {
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(mg_ui::Panel::Palette));
    {
        let app = h.state_mut();
        app.palette.selected = previewed(kind);
        let p = &mut app.palette;
        (p.tiles, p.prefabs, p.lights, p.start) = (false, false, false, false);
        app.settings.palette_gallery = false;
        match kind {
            Kind::Tiles => p.tiles = true,
            Kind::Blueprint(k, gallery) => {
                (p.kind, p.custom) = (k, false);
                app.settings.palette_gallery = gallery;
            }
            Kind::Prefabs => p.prefabs = true,
            Kind::Lights => p.lights = true,
            Kind::Start => p.start = true,
        }
    }
    settle(h);
    if matches!(kind, Kind::Blueprint(..)) {
        expand_all_in_the_dock(h);
    }
    h.state_mut().actions.push(mg_ui::Action::ShowPanel(front));
    settle(h);
    assert_eq!(h.state().right_dock_shows(), Some(front));
}

/// The dock's nodes below its header (the type strip, the type's name and
/// source, the search: 110 points), at least: the list's rows or
/// pictures, or the type's own controls. Fewer, the palette is empty for
/// the type.
fn body_nodes(h: &Harness<'_, Moonglow>) -> usize {
    let dock = right_dock_rect(h);
    let header = dock.top() + 110.0;
    let own = dock_nodes(h).own;
    own.iter().filter(|(name, r, _)| !name.ends_with("\"\"") && r.top() > header).count()
}

/// The Preview's named nodes in its body: its words with no blueprint
/// chosen, or the blueprint's fields and what is under them.
fn preview_nodes(h: &Harness<'_, Moonglow>) -> usize {
    let body = h.state().preview_panel_rect().expect("the Preview's body");
    let own = dock_nodes(h).own;
    own.iter().filter(|(name, r, _)| !name.ends_with("\"\"") && body.intersects(*r)).count()
}

/// The fewest body nodes each type shows in the sweeps (at the narrowest,
/// the most in its rows), with the Palette in front ([`body_nodes`]): a
/// list's toolbar and rows, the Gallery's pictures, the tiles' brushes,
/// prefabs' and lights' and the start location's controls; with the
/// Preview ([`preview_nodes`]): its words with no blueprint chosen, or a
/// blueprint's names and values.
fn least_body(kind: Kind, front: mg_ui::Panel) -> usize {
    match (front, kind) {
        (mg_ui::Panel::Preview, Kind::Tiles) => 1,
        (mg_ui::Panel::Preview, _) => 6,
        // (A Gallery of few blueprints in the narrow dock, its pictures
        // under the Group by row it has there since M4's U6: two rows.)
        (_, Kind::Blueprint(_, true)) => 8,
        (_, Kind::Tiles | Kind::Blueprint(..)) => 10,
        (_, Kind::Prefabs | Kind::Lights) => 3,
        (_, Kind::Start) => 1,
    }
}

/// The sweep: each type of palette at each of `widths` (given by `set`,
/// the dock's width then measured), once with each tab in front (the
/// Palette's, then the Preview's showing [`previewed`]): nothing wrong
/// ([`dock_wrong`]), and on each the panel's body ([`least_body`]).
fn sweep(
    h: &mut Harness<'_, Moonglow>,
    widths: &[f32],
    set: &dyn Fn(&mut Harness<'_, Moonglow>, f32),
) -> (Vec<String>, usize) {
    let (mut wrong, mut seen) = (Vec::new(), 0);
    for front in [mg_ui::Panel::Palette, mg_ui::Panel::Preview] {
        for kind in every_kind() {
            show_kind(h, kind, front);
            for &width in widths {
                set(h, width);
                settle(h);
                let at = format!("{front:?}: {kind:?} at {:.0}", right_dock_rect(h).width());
                wrong.extend(dock_wrong(h, &at, &mut seen));
                let body = match front {
                    mg_ui::Panel::Preview => preview_nodes(h),
                    _ => body_nodes(h),
                };
                if body < least_body(kind, front) {
                    wrong.push(format!("{at}: {body} nodes in its body: an empty panel"));
                }
            }
        }
    }
    (wrong, seen)
}

/// The palette inside the Right Dock at every width from its least, 280,
/// to 600, 8 points apart, on every type of palette (the tiles' with an
/// area open, each blueprint type, in the Gallery too where it has
/// pictures, prefabs, lights, the start location), each with something
/// in it, and again with the Preview's tab in front showing a blueprint
/// ([`previewed`]): nothing of either panel lies outside the dock, under its fold
/// button or over another of its widgets, and nothing else lies over the
/// dock ([`dock_wrong`]). (With the palettes' pane dragged to about 135
/// px, a blueprint type's list toolbar spilled left under its fold
/// button: the dock is never so narrow. Narrower than 280, in a narrow
/// window: `the_palette_fits_the_right_dock_in_the_narrowest_window`.)
#[test]
fn the_palette_fits_the_right_dock_from_its_least_width_to_600() {
    let Some((mut h, _)) = area_ui_harness("right-dock-sweep") else { return };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    h.set_size(egui::vec2(1600.0, 900.0));
    settle(&mut h);
    let widths: Vec<f32> = if mg_testkit::full_corpus() {
        (280..=600).step_by(8).map(|w| w as f32).collect()
    } else {
        vec![280.0, 300.0, 320.0, 360.0, 400.0, 480.0, 540.0, 600.0]
    };
    let set = |h: &mut Harness<'_, Moonglow>, width: f32| {
        right_dock_width(h, width);
        settle(h);
        let dock = right_dock_rect(h);
        assert!((dock.width() - width).abs() < 1.5, "{width}: {dock:?}");
    };
    let (wrong, seen) = sweep(&mut h, &widths, &set);
    let floor = if mg_testkit::full_corpus() { 20_000 } else { 3_500 };
    assert!(seen > floor, "the panel's nodes looked at: {seen}");
    assert!(wrong.is_empty(), "{} found:\n{}", wrong.len(), wrong.join("\n"));
}

/// The palette in the Right Dock in the narrowest windows, where the
/// window's width folds it and the builder unfolds it by hand (M3 T14):
/// at critical narrow window widths, the dock at its 280 beside the Left Dock's strip.
#[test]
fn the_palette_fits_the_right_dock_in_the_narrowest_window() {
    let Some((mut h, _)) = area_ui_harness("right-dock-sweep-narrow") else { return };
    let set = |h: &mut Harness<'_, Moonglow>, window: f32| {
        h.set_size(egui::vec2(window, 800.0));
        settle(h);
        unfold_right_dock(h);
        settle(h);
        let dock = right_dock_rect(h).width();
        assert!((dock - mg_ui::RIGHT_DOCK_LEAST).abs() < 1.0, "{window}: the dock {dock}");
    };
    let windows: Vec<f32> = if mg_testkit::full_corpus() {
        (420..=796).step_by(8).map(|w| w as f32).collect()
    } else {
        vec![420.0, 600.0, 795.0]
    };
    let (wrong, seen) = sweep(&mut h, &windows, &set);
    let floor = if mg_testkit::full_corpus() { 5_000 } else { 300 };
    assert!(seen > floor, "the panel's nodes looked at: {seen}");
    assert!(wrong.is_empty(), "{} found:\n{}", wrong.len(), wrong.join("\n"));
}

/// F6 gives the arrow keys to the panes left to right and then down: the
/// Left Dock's panel, the Outliner under it, the editor area (the area's
/// view), the Right Dock's
/// Palette panel, the Bottom Dock's log, and round; Shift+F6 the other
/// way. A folded Right Dock is passed over.
#[test]
fn f6_steps_through_the_docks_and_the_editor_area() {
    let Some((mut h, area)) = area_harness("right-dock-f6") else { return };
    // (The builder unfolds the Left Dock, folded at this width: M3 T14.)
    unfold_left_dock(&mut h);
    h.state_mut().settings.hide_log = false;
    settle(&mut h);
    // (The pointer in the area's view: the keys are its.)
    let centre = h.state().area_views[&area].rect.center();
    h.hover_at(centre);
    settle(&mut h);
    let keys = |h: &Harness<'_, Moonglow>| mg_ui::palette_view::arrow_keys_are(&h.ctx);
    assert_eq!(keys(&h), "Area");
    let step = |h: &mut Harness<'_, Moonglow>, back: bool| {
        let m = if back { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
        h.key_press_modifiers(m, egui::Key::F6);
        settle(h);
        keys(h)
    };
    // (Away from the view, which takes the keys back while the pointer
    // is in it.)
    h.hover_at(egui::pos2(centre.x, 20.0));
    settle(&mut h);
    // (The Outliner under the Left Dock's tabs, with the area in front:
    // M3's T13.)
    let forward: Vec<String> = (0..5).map(|_| step(&mut h, false)).collect();
    assert_eq!(forward, ["Palette", "Log", "Tree", "Outliner", "Area"]);
    let back: Vec<String> = (0..5).map(|_| step(&mut h, true)).collect();
    assert_eq!(back, ["Outliner", "Tree", "Log", "Palette", "Area"]);
    // Folded, the Right Dock is passed over.
    fold_palette(h.state_mut());
    settle(&mut h);
    let forward: Vec<String> = (0..4).map(|_| step(&mut h, false)).collect();
    assert_eq!(forward, ["Log", "Tree", "Outliner", "Area"]);
}

/// A settings file of an older Moonglow, with the palettes split off the
/// middle's left (their own place, `split left 300`), a kind kept in the
/// palettes' pane (place `palettes`) and the palettes folded away: it
/// reads with no warning; the app opened with it has none of those
/// places, every other as it was, and the Right Dock folded (the
/// palettes were), its strip at the window's right; Tools › Palettes
/// unfolds it.
#[test]
fn old_settings_with_the_palettes_places_open_right() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-right-dock-old-settings");
    let old = mg_ui::Settings {
        window_places: vec![
            ("palette".into(), "split left 300".into()),
            ("factions".into(), "palettes".into()),
            ("manual".into(), "split below 330".into()),
        ],
        window_sizes: vec![("palette".into(), [400, 700]), ("script".into(), [1100, 700])],
        hide_palettes: true,
        ..Default::default()
    };
    let file = dir.join("app.ron");
    let map: std::collections::HashMap<String, String> =
        [("moonglow-settings".to_string(), old.saved_text())].into_iter().collect();
    std::fs::write(&file, ron::to_string(&map).unwrap()).unwrap();
    let read = mg_ui::Settings::read_eframe(&file, "moonglow-settings");
    assert!(read.unread.is_empty() && read.unreadable.is_none(), "{:?}", read.problem());
    assert!(read.kept.is_none(), "nothing put aside");
    let migrated = Moonglow::with_settings(read.settings, Box::new(NoDialogs::default()));
    let app = &migrated;
    assert_eq!(app.settings.window_places, [("manual".to_string(), "split below 330".to_string())]);
    // (The script's size kept before the theme, 8% taller once, M3 T11.)
    assert_eq!(app.settings.window_sizes, [("script".to_string(), [1100, 756])]);
    let said: Vec<_> =
        (app.log.entries.iter()).filter(|(level, _)| *level != mg_ui::Level::Info).collect();
    assert!(said.is_empty(), "no warning: {said:?}");
    // The window with them (the game's data read as the tests read it).
    let mut app = game_app(&root, None);
    let s = &migrated.settings;
    app.settings.window_places = s.window_places.clone();
    app.settings.window_sizes = s.window_sizes.clone();
    app.settings.hide_palettes = s.hide_palettes;
    let path = sample_module(&dir);
    app.open_module(&path);
    let mut h = harness(app, 1400.0, 800.0);
    settle(&mut h);
    assert!(folded(&h), "folded, as the palettes were");
    let show = h.get_by_label("Show the Right Dock").rect();
    assert!(show.right() > 1400.0 - 60.0, "at the window's right: {show:?}");
    // The Faction Editor, kept in the palettes' pane: where its kind
    // opens, a window of its own.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Factions));
    settle(&mut h);
    let at = h.state().dock.find_tab(&Tab::Factions).unwrap();
    assert!(!at.surface.is_main(), "a window of its own");
    menu_command(&mut h, "Tools", "Palettes");
    settle(&mut h);
    assert!(!folded(&h));
}

/// The settings as JSON (a settings file is not; a plugin's or a test's
/// may be) with the palettes' places: migrated as the app takes them.
#[test]
fn json_settings_with_the_palettes_places_open_without_them() {
    let json = r#"{
        "window_places": [["palette", "split left 300"], ["journal", "palettes"], ["script", "middle"]],
        "window_sizes": [["palette", [400, 700]]],
        "hide_palettes": true
    }"#;
    let read: mg_ui::Settings = serde_json::from_str(json).unwrap();
    assert_eq!(read.window_places.len(), 3, "read as it is");
    let app = Moonglow::with_settings(read, Box::new(NoDialogs::default()));
    assert_eq!(app.settings.window_places, [("script".to_string(), "middle".to_string())]);
    assert!(app.settings.window_sizes.is_empty());
    assert!(app.settings.hide_palettes);
}

/// A press in the Palette panel makes it the plugins' "pane last clicked
/// in" (as a press in the palettes' tab did): a command from the Plugins
/// menu then runs on the blueprint chosen in the palette, not on what the
/// module tree has chosen.
#[test]
fn a_press_in_the_palette_makes_it_the_plugins_pane() {
    let Some((mut h, _)) = area_ui_harness("right-dock-plugin-pane") else { return };
    {
        let p = &mut h.state_mut().palette;
        (p.tiles, p.kind, p.custom) = (false, BlueprintKind::Waypoint, false);
        p.filter = "nw_wp_tavern".into();
    }
    settle(&mut h);
    let tavern = h.state().game.as_deref().unwrap().string(mg_core::StrRef(69068)).unwrap();
    // (The tree's choice, and its pane the one clicked in last.)
    let start = ResKey::parse("start", ResType::ARE).unwrap();
    h.state_mut().tree_selected = [start].into_iter().collect();
    h.state_mut().plugins.pane = Some(mg_ui::plugins::Pane::Tree);
    h.get_by_label(&tavern).click();
    settle(&mut h);
    assert_eq!(h.state().plugins.pane, Some(mg_ui::plugins::Pane::Palette));
    let chosen = h.state().palette.selected.expect("the waypoint chosen");
    assert_eq!(h.state().plugin_selection(), [mg_plugin::Selected::Blueprint(chosen)]);
    // A press in the panel away from its rows: the palette's still.
    h.state_mut().plugins.pane = Some(mg_ui::plugins::Pane::Tree);
    // (The types' row, or the dropdown in a narrow dock, M3 T14: a press
    // on its frame's edge, which opens nothing.)
    let types = palette_types(&h).expect("the palette's types").rect();
    click_pos(&h, egui::pos2(types.right() - 1.0, types.center().y));
    settle(&mut h);
    assert_eq!(h.state().plugins.pane, Some(mg_ui::plugins::Pane::Palette));
}

/// A window maximized over the whole window (the docks too) is put back
/// by a double click on its bar wherever the bar is: over the Left Dock,
/// the editor area or the Right Dock. (Its bar's clicks were cut to the
/// editor area: over a dock, a double click did nothing.)
#[test]
fn a_maximized_window_s_bar_puts_it_back_over_the_docks() {
    let Some((mut h, area)) = area_ui_harness("right-dock-maximized") else { return };
    // (A window wide enough that no width folds a dock: the test reads the
    // docks as the builder left them, M3 T14.)
    wide_window(&mut h);
    let props = Tab::AreaProperties(area);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(props.clone()));
    settle(&mut h);
    let pane = |h: &Harness<'_, Moonglow>| {
        let path = h.state().dock.find_tab(&props).unwrap();
        h.state().dock.iter_leaves().find(|(p, _)| p.surface == path.surface).unwrap().1.rect
    };
    let first = pane(&h);
    let left = left_dock_rect(&h).right() - 40.0;
    let area_tab = Tab::Area(area);
    let middle = h
        .state()
        .dock
        .iter_leaves()
        .find(|(_, l)| l.tabs.contains(&area_tab))
        .unwrap()
        .1
        .rect
        .center()
        .x;
    let right = right_dock_rect(&h).center().x;
    for x in [left, middle, right] {
        h.state_mut().actions.push(mg_ui::Action::ToggleMaximize(props.clone()));
        settle(&mut h);
        let big = pane(&h);
        assert!(big.width() > first.width() + 200.0, "maximized: {big:?}");
        let at = egui::pos2(x, big.top() + 10.0);
        h.hover_at(at);
        settle(&mut h);
        for _ in 0..2 {
            press(&h, at, true, egui::Modifiers::NONE);
            press(&h, at, false, egui::Modifiers::NONE);
        }
        settle(&mut h);
        assert!((pane(&h).size() - first.size()).length() < 3.0, "put back from {x}");
        h.hover_at(at + egui::vec2(0.0, 300.0));
        settle(&mut h);
        // (Until these clicks are too long ago to make a triple click with
        // the next two: egui counts clicks together by the time between.)
        let apart = 2.0 * h.ctx.options(|o| o.input_options.max_double_click_delay);
        advance_clock(&mut h, apart + 0.1);
    }
}

/// The palette's scroll bar, half way down the Right Dock at its outer
/// edge: a press on it scrolls the list and folds nothing. (The dock's
/// fold button, on its tab bar, and its edge dragged high and low:
/// `windows::each_side_dock_folds_by_one_button_on_its_tab_bar`.)
#[test]
fn a_press_on_the_palette_s_scroll_bar_scrolls_it() {
    let Some((mut h, _)) = area_ui_harness("right-dock-scroll-bar") else { return };
    // (1400 wide: under it the dock is at first its narrow 280, M3 T14,
    // and the palette's toolbar wraps below where the list is read.)
    h.set_size(egui::vec2(1400.0, 800.0));
    {
        let p = &mut h.state_mut().palette;
        (p.tiles, p.kind, p.custom) = (false, BlueprintKind::Placeable, false);
    }
    settle(&mut h);
    // Every category open: a list longer than the dock.
    expand_all_in_the_dock(&mut h);
    let dock = right_dock_rect(&h);
    let before = top_label(&h);
    // The bar inside the panel's 8 px margin, at the dock's outer edge,
    // half way down (the kit's bar: 4 wide, 2 from the list's side).
    let at = egui::pos2(dock.right() - 12.0, dock.center().y);
    drag(&mut h, at, at + egui::vec2(0.0, 120.0));
    settle(&mut h);
    assert!(!h.state().settings.hide_palettes, "the dock left open");
    assert_ne!(top_label(&h), before, "the list scrolled");
}

/// The foot of the palettes' section: over Properties' section where the
/// Right Dock stacks them (M4's U6, from 1400), else the dock's.
fn palette_bottom(h: &Harness<'_, Moonglow>) -> f32 {
    let note = h.query_by_label(mg_ui::properties_panel::NOTHING_SELECTED).map(|n| n.rect().top());
    // (The note 8 under Properties' 26 point header.)
    note.map_or_else(|| right_dock_rect(h).bottom(), |top| top - 34.0)
}

/// The palette's lists keep their own scroll places: the placeables'
/// scrolled down stays so through the tiles palette shown and back, the
/// tiles' list at its top meanwhile; and the Left Dock's tree keeps its
/// place too (each scroll area under an id of its own).
#[test]
fn the_palette_s_lists_keep_their_own_scroll_places() {
    let Some((mut h, _)) = area_ui_harness("right-dock-scroll-places") else { return };
    // (1400 wide: under it the dock is at first its narrow 280, M3 T14,
    // and the palette's toolbar wraps below where the list is read.)
    h.set_size(egui::vec2(1400.0, 800.0));
    let set = |h: &mut Harness<'_, Moonglow>, tiles: bool| {
        let p = &mut h.state_mut().palette;
        (p.tiles, p.kind, p.custom) = (tiles, BlueprintKind::Placeable, false);
        settle(h);
    };
    set(&mut h, false);
    expand_all_in_the_dock(&mut h);
    let dock = right_dock_rect(&h);
    let at_top = top_label(&h);
    let over = egui::pos2(dock.center().x, palette_bottom(&h) - 100.0);
    h.hover_at(over);
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -2000.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    // (egui's scrolling is animated: until the list is still.)
    at_rest(&mut h, "the scrolled list", &top_row);
    let scrolled = top_label(&h);
    assert_ne!(scrolled, at_top, "scrolled");
    let tree = h.state().tree_cursor;
    set(&mut h, true);
    let tiles_top = top_label(&h);
    set(&mut h, false);
    at_rest(&mut h, "the placeables' list", &top_row);
    assert_eq!(top_label(&h), scrolled, "the placeables' list where it was");
    set(&mut h, true);
    assert_eq!(top_label(&h), tiles_top, "the tiles' list where it was");
    assert_eq!(h.state().tree_cursor, tree);
}

/// View › Reset Layout puts the Right Dock back as it is at first:
/// unfolded, 320 points wide, however it was left.
#[test]
fn reset_layout_puts_the_right_dock_back_at_320() {
    let Some(mut h) = dock_harness("ui-right-dock-reset", 1400.0) else { return };
    right_dock_width(&mut h, 470.0);
    settle(&mut h);
    assert!((right_dock_rect(&h).width() - 470.0).abs() < 1.5);
    fold_palette(h.state_mut());
    settle(&mut h);
    menu_command(&mut h, "View", "Reset Layout");
    settle(&mut h);
    assert!(!folded(&h));
    let width = right_dock_rect(&h).width();
    let want = mg_uikit::metrics::RIGHT_DOCK;
    assert!((width - want).abs() < 1.5, "{width}, not {want}");
}

/// In the least window (and at 460, 480, 500 and 600), where both side
/// docks do not fit (under 962, M3 T14), the Right Dock unfolded by hand
/// after the Left Dock, which it folds to its strip: nothing panics, the
/// Left Dock's strip and its chevron left of the Right Dock's fold button
/// and apart from it, the Right Dock inside the window (narrower than its
/// least width where the window has not the room: never past its edge),
/// nothing in the Right Dock outside it or over another of its widgets,
/// nothing else drawn across its edges ([`dock_wrong`]), and at 600
/// nothing in the window overlaps. (The Bottom Dock's tab bar gives way in
/// a narrow dock since T7: status_bar.rs's
/// `the_bottom_dock_s_tab_and_tools_never_overlap`.)
#[test]
fn the_least_window_holds_the_right_dock_beside_the_left_dock_s_strip() {
    let Some(mut h) = dock_harness("ui-right-dock-least-window", 1400.0) else { return };
    // (Every group of the palette open: its rows in the dock to look at,
    // now that its types are one dropdown under 300 points of panel, M3
    // T14, where they were thirteen icons.)
    {
        let p = &mut h.state_mut().palette;
        (p.tiles, p.kind, p.custom) = (false, BlueprintKind::Placeable, false);
    }
    settle(&mut h);
    expand_all_in_the_dock(&mut h);
    let sizes = [
        mg_ui::LEAST_WINDOW_SIZE,
        egui::vec2(460.0, 400.0),
        egui::vec2(480.0, 400.0),
        egui::vec2(500.0, 450.0),
        egui::vec2(600.0, 500.0),
    ];
    let mut seen = 0;
    for size in sizes {
        h.set_size(size);
        settle(&mut h);
        // (Folded by the window's width there: unfolded by hand, the Left
        // Dock first, then the Right Dock, which folds the Left Dock, both
        // not fitting: M3 T14.)
        unfold_left_dock(&mut h);
        unfold_right_dock(&mut h);
        settle(&mut h);
        let shows = (h.state().left_dock_shows(), h.state().right_dock_shows());
        assert!(
            shows.0.is_none() && shows.1.is_some(),
            "at {size:?}: the Right Dock alone {shows:?}"
        );
        let window = h.ctx.content_rect();
        let left = h.get_by_label("Show the Left Dock").rect();
        let right = h.get_by_label("Fold the Right Dock").rect();
        let both = left.intersect(right);
        assert!(!both.is_positive(), "at {size:?}: {left:?} {right:?}");
        assert!(left.right() <= right.left() + 0.5, "the Left Dock's first: {left:?} {right:?}");
        let dock = right_dock_rect(&h);
        assert!(window.expand(0.5).contains_rect(dock), "at {size:?}: {dock:?} in {window:?}");
        let wrong = dock_wrong(&h, &format!("{size:?}"), &mut seen);
        assert!(wrong.is_empty(), "in the Right Dock:\n{}", wrong.join("\n"));
        if size.x >= 600.0 {
            let found = overlapping(&h);
            assert!(found.is_empty(), "at {size:?}:\n{}", found.join("\n"));
        }
    }
    assert!(seen > 100, "the dock's nodes looked at: {seen}");
}

/// The Right Dock's inner edge dragged by `by` (to the left, wider), 150
/// points down from its top.
fn drag_edge(h: &mut Harness<'_, Moonglow>, by: f32) {
    let dock = right_dock_rect(h);
    let from = egui::pos2(dock.left() + 1.0, dock.top() + 150.0);
    drag(h, from, from - egui::vec2(by, 0.0));
    settle(h);
}

/// The Right Dock's width now (it must be shown).
fn right_width(h: &Harness<'_, Moonglow>) -> f32 {
    right_dock_rect(h).width()
}

/// In a window under 1400 (1280: a 1920 screen at 150%), the Right Dock
/// opens at its narrow 280 and its edge is dragged there as in any
/// window: wider, so that a long blueprint name in the palette reads
/// whole, then narrower; the width dragged to is kept, and drawn again in
/// a wider window. A name still cut short shows whole under the pointer.
/// (BR101, reported by a builder: from M3 T14 until then the dock was
/// held at 280 under 1400, its edge fixed.)
#[test]
fn a_narrow_window_s_right_dock_is_dragged() {
    let Some(mut h) = dock_harness("ui-right-dock-narrow-dragged", 1280.0) else { return };
    unfold_right_dock(&mut h);
    let first = right_width(&h);
    assert!((first - mg_ui::RIGHT_DOCK_LEAST).abs() < 1.0, "280 at first: {first}");
    drag_edge(&mut h, 200.0);
    let wider = right_width(&h);
    assert!((wider - first - 200.0).abs() < 2.0, "dragged wider: {first} -> {wider}");
    assert_eq!(h.state().settings.right_dock_width, Some(wider.round() as u32));
    // (From just outside it as well, where the seam over the editor area
    // takes the drag.)
    let dock = right_dock_rect(&h);
    let from = egui::pos2(dock.left() - 2.0, dock.top() + 150.0);
    drag(&mut h, from, from + egui::vec2(80.0, 0.0));
    settle(&mut h);
    let narrower = right_width(&h);
    assert!((narrower - (wider - 80.0)).abs() < 2.0, "dragged narrower: {wider} -> {narrower}");
    // (Never past two fifths of the window.)
    drag_edge(&mut h, 600.0);
    assert!((right_width(&h) - 1280.0 * 0.4).abs() < 1.0, "at most 512: {}", right_width(&h));
    drag_edge(&mut h, -(1280.0 * 0.4 - narrower));
    assert!((right_width(&h) - narrower).abs() < 2.0, "back: {}", right_width(&h));
    let kept = right_width(&h);
    h.set_size(egui::vec2(1600.0, 800.0));
    settle(&mut h);
    assert!((right_width(&h) - kept).abs() < 1.0, "{kept} at 1600 too: {}", right_width(&h));
    h.set_size(egui::vec2(1280.0, 800.0));
    settle(&mut h);
    unfold_right_dock(&mut h);
    assert!((right_width(&h) - kept).abs() < 1.0, "{kept} at 1280 again: {}", right_width(&h));
    // A row's name whole under the pointer, with its ResRef.
    {
        let p = &mut h.state_mut().palette;
        (p.tiles, p.kind, p.custom) = (false, BlueprintKind::Waypoint, false);
        p.filter = "nw_wp_tavern".into();
    }
    settle(&mut h);
    let tavern = h.state().game.as_deref().unwrap().string(mg_core::StrRef(69068)).unwrap();
    let row = palette_row(&h, &tavern).rect();
    h.hover_at(row.center());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while h.query_by_label("ResRef nw_wp_tavern").is_none() && std::time::Instant::now() < deadline
    {
        h.run();
    }
    let line = h.query_by_label("ResRef nw_wp_tavern").expect("the row's tip").rect();
    let named = h.query_all_by_label(&tavern).any(|n| !row.contains(n.rect().center()));
    assert!(named, "the tip names {tavern} whole, beside its ResRef at {line:?}");
}

/// The width the Right Dock is given is kept apart from the width it is
/// drawn at: dragged to 470, it is narrower in a window under 1400 (900,
/// then 700: held to two fifths of the window and the editor area's
/// least, 360 at 900 and its least 280 at 700) and 470 again when the
/// window is wide again (it stayed as narrow as the narrowest window, for
/// good: egui kept the width drawn as the panel's); dragged again, the
/// width dragged to is kept through the narrow window; the width chosen
/// is saved and read back by the next run, which opens in a narrow window
/// without losing it. (From M3 T14 until BR101 a window under 1400 held
/// it at 280, its edge fixed: `a_narrow_window_s_right_dock_is_dragged`.)
#[test]
fn the_right_dock_keeps_its_width_through_a_narrow_window() {
    let Some(mut h) = dock_harness("ui-right-dock-width-kept", 1400.0) else { return };
    // (Under 796 the window's width folds it: unfolded there by hand, as a
    // builder would, M3 T14.)
    let size = |h: &mut Harness<'_, Moonglow>, width: f32| {
        h.set_size(egui::vec2(width, 800.0));
        settle(h);
        unfold_right_dock(h);
    };
    let first = right_width(&h);
    drag_edge(&mut h, 150.0);
    let wide = right_width(&h);
    assert!((wide - first - 150.0).abs() < 2.0, "dragged: {first} -> {wide}");
    assert_eq!(h.state().settings.right_dock_width, Some(wide.round() as u32));
    size(&mut h, 900.0);
    let at_900 = right_width(&h);
    assert!((at_900 - 360.0).abs() < 1.0, "two fifths of 900: {at_900}");
    size(&mut h, 700.0);
    let at_700 = right_width(&h);
    assert!((at_700 - mg_ui::RIGHT_DOCK_LEAST).abs() < 1.0, "the least 280 at 700: {at_700}");
    assert_eq!(h.state().settings.right_dock_width, Some(wide.round() as u32), "kept");
    size(&mut h, 1400.0);
    assert!((right_width(&h) - wide).abs() < 1.0, "{wide} again, not {}", right_width(&h));
    // Dragged at 1400, narrower: the width dragged to, kept through the
    // narrow window.
    drag_edge(&mut h, -40.0);
    let dragged = right_width(&h);
    assert!((dragged - (wide - 40.0)).abs() < 2.0, "dragged: {wide} -> {dragged}");
    size(&mut h, 900.0);
    size(&mut h, 1400.0);
    assert!((right_width(&h) - dragged).abs() < 1.0, "{dragged} kept, not {}", right_width(&h));
    // Saved, and read back by the next run, in a window too narrow for it.
    let dir = mg_testkit::scratch_dir("ui-right-dock-width-kept-again");
    let file = dir.join("app.ron");
    let map: std::collections::HashMap<String, String> =
        [("moonglow-settings".to_string(), h.state().settings.saved_text())].into_iter().collect();
    std::fs::write(&file, ron::to_string(&map).unwrap()).unwrap();
    let read = mg_ui::Settings::read_eframe(&file, "moonglow-settings");
    assert!(read.unread.is_empty() && read.unreadable.is_none(), "{:?}", read.problem());
    let migrated = Moonglow::with_settings(read.settings, Box::new(NoDialogs::default()));
    let root = mg_testkit::nwn_root().unwrap();
    let mut app = game_app(&root, None);
    app.settings = migrated.settings;
    app.open_module(&sample_module(&dir));
    let mut h = harness(app, 700.0, 800.0);
    settle(&mut h);
    unfold_right_dock(&mut h);
    assert!(right_width(&h) < dragged - 20.0, "held to the narrow window");
    assert_eq!(h.state().settings.right_dock_width, Some(dragged.round() as u32), "not lost");
    size(&mut h, 1400.0);
    assert!((right_width(&h) - dragged).abs() < 1.0, "{dragged} again, not {}", right_width(&h));
}

/// A Right Dock width egui kept from an earlier run (under the panel's
/// id, before the width chosen was kept apart) is taken as the width
/// chosen, once: drawn so where the window has the room, and kept as it
/// is in a window without it.
#[test]
fn a_width_kept_by_an_earlier_run_is_the_right_dock_s() {
    let Some(root) = mg_testkit::nwn_root() else {
        eprintln!("skipped: no game install");
        return;
    };
    let dir = mg_testkit::scratch_dir("ui-right-dock-width-before");
    let path = sample_module(&dir);
    for window in [1400.0, 700.0] {
        let mut app = game_app(&root, None);
        assert_eq!(app.settings.right_dock_width, None);
        app.open_module(&path);
        let mut h = harness(app, window, 800.0);
        // (Folded by the width at 700: the builder unfolds it, M3 T14.)
        unfold_right_dock(&mut h);
        // (Settings with no width chosen, and the width egui kept for the
        // panel: as an earlier version's run left them, its sizes not yet
        // taken, `Settings::dock_sizes_taken`.)
        h.state_mut().settings.right_dock_width = None;
        h.state_mut().settings.dock_sizes_taken = false;
        let rect = egui::Rect::from_min_size(egui::pos2(900.0, 40.0), egui::vec2(430.0, 600.0));
        let state = egui::containers::panel::PanelState { outer_rect: rect };
        h.ctx.data_mut(|d| d.insert_persisted(egui::Id::unique("right-dock"), state));
        settle(&mut h);
        assert_eq!(h.state().settings.right_dock_width, Some(430), "at {window}");
        let width = right_width(&h);
        if window > 1000.0 {
            assert!((width - 430.0).abs() < 1.0, "{width}");
        } else {
            assert!(width < 400.0, "held to the window at {window}: {width}");
            h.set_size(egui::vec2(1400.0, 800.0));
            settle(&mut h);
            assert!((right_width(&h) - 430.0).abs() < 1.0, "{}", right_width(&h));
        }
    }
}

/// With no module open and the Right Dock the only dock shown (Tools ›
/// Palettes; no Resources panel asked for), F6 and Shift+F6 still go round
/// the panes: from the editor area to the Right Dock's Palette panel, the
/// Bottom Dock's log and back. (They were grayed: Next Pane counted the
/// Left Dock's panels only.) No game data is needed for it.
#[test]
fn f6_reaches_the_right_dock_with_no_module() {
    let mut h = harness(app_with(Vec::new()), 1400.0, 800.0);
    h.state_mut().settings.hide_log = false;
    settle(&mut h);
    assert!(h.query_by_label("Fold the Left Dock").is_none(), "no Left Dock");
    menu_command(&mut h, "Tools", "Palettes");
    settle(&mut h);
    assert!(palette_shown(h.state()));
    h.get_by_label("Fold the Right Dock");
    let keys = |h: &Harness<'_, Moonglow>| mg_ui::palette_view::arrow_keys_are(&h.ctx);
    let step = |h: &mut Harness<'_, Moonglow>, back: bool| {
        let m = if back { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
        h.key_press_modifiers(m, egui::Key::F6);
        settle(h);
        keys(h)
    };
    let forward: Vec<String> = (0..3).map(|_| step(&mut h, false)).collect();
    assert_eq!(forward, ["Palette", "Log", "Area"], "F6");
    let back: Vec<String> = (0..3).map(|_| step(&mut h, true)).collect();
    assert_eq!(back, ["Log", "Palette", "Area"], "Shift+F6");
    // The Log closed, the Right Dock and the editor area alone.
    h.state_mut().settings.hide_log = true;
    settle(&mut h);
    let forward: Vec<String> = (0..2).map(|_| step(&mut h, false)).collect();
    assert_eq!(forward, ["Palette", "Area"], "F6 with the log closed");
}

/// Tools › Palettes with no game data read shows the Right Dock all the
/// same, its Palette panel saying so (as the palettes' pane did; it did
/// nothing), with no module open and with one; View › Right Dock is then
/// enabled, ticked, and folds it to its strip, whose Palette button and
/// the button beside it bring it back.
#[test]
fn tools_palettes_without_game_data_says_so() {
    let dir = mg_testkit::scratch_dir("ui-right-dock-no-game");
    let path = sample_module(&dir);
    for module in [false, true] {
        let mut app = app_with(Vec::new());
        app.settings.no_last_area = true;
        if module {
            app.open_module(&path);
        }
        let mut h = harness(app, 1400.0, 800.0);
        settle(&mut h);
        assert!(h.state().game.is_none());
        assert!(h.query_by_label("Fold the Right Dock").is_none(), "{module}: not at first");
        h.get_by_label("View").click();
        h.run();
        let grayed = h.get_by_label("Right Dock").accesskit_node().is_disabled();
        assert!(grayed, "{module}: View › Right Dock grayed with no panel to show");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        menu_command(&mut h, "Tools", "Palettes");
        settle(&mut h);
        assert!(palette_shown(h.state()), "{module}: shown");
        h.get_by_label("Fold the Right Dock");
        let said = h.get_by_label("No game data.").rect();
        let dock = right_dock_rect(&h);
        assert!(dock.contains_rect(said), "{module}: said in the dock: {said:?} {dock:?}");
        // View › Right Dock: enabled, ticked, folds it.
        h.get_by_label("View").click();
        h.run();
        let checkbox = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.role() == egui::accesskit::Role::CheckBox
                && n.label().as_deref() == Some("Right Dock")
        };
        let row = h.get(egui_kittest::kittest::by().predicate(checkbox));
        let row = row.accesskit_node();
        assert!(!row.is_disabled(), "{module}: View › Right Dock enabled");
        assert_eq!(row.toggled(), Some(egui::accesskit::Toggled::True), "{module}: ticked");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        menu_command(&mut h, "View", "Right Dock");
        settle(&mut h);
        assert!(h.state().settings.hide_palettes, "{module}: folded");
        assert!(h.query_by_label("No game data.").is_none());
        h.get_by_label("Right Dock").get_by_label("Palette").click();
        settle(&mut h);
        assert!(palette_shown(h.state()), "{module}: the strip's Palette button");
        h.get_by_label("No game data.");
        h.get_by_label("Fold the Right Dock").click();
        settle(&mut h);
        h.get_by_label("Show the Right Dock").click();
        settle(&mut h);
        assert!(palette_shown(h.state()), "{module}: the button beside the strip");
    }
}

/// The area harness with tools that dock as tabs in the editor area's
/// middle (Module Properties, scripts, the manual: `window_places`), Module
/// Properties (which the module opened in a window) closed.
fn follow_harness(name: &str) -> Option<(Harness<'static, Moonglow>, ResRef)> {
    let (mut h, area) = area_ui_harness(name)?;
    close_windows(&mut h);
    let middle = |kind: &str| (kind.to_string(), "middle".to_string());
    h.state_mut().settings.window_places =
        vec![middle("module-properties"), middle("script"), middle("manual")];
    settle(&mut h);
    Some((h, area))
}

/// Whether the Right Dock is drawn, and if not, that nothing of it is
/// left: no fold button, no strip, no tab bar, no edge to drag, nothing
/// recorded of where it was.
fn right_dock_drawn(h: &Harness<'_, Moonglow>) -> bool {
    let drawn = h.state().right_dock_rect().is_some();
    let folded = h.query_by_label("Show the Right Dock").is_some();
    if drawn || folded {
        return true;
    }
    assert!(h.query_by_label("Fold the Right Dock").is_none(), "a fold button with no dock");
    assert!(h.query_by_label(mg_ui::RIGHT_DOCK).is_none(), "a tab bar or strip with no dock");
    assert!(h.state().preview_panel_rect().is_none(), "a Preview's place kept");
    let handles = ["right-dock", "right-dock-strip"]
        .map(|id| mg_ui::panel_id(&h.ctx, id).with("__resize").value());
    let fold = egui::Id::unique("right-dock-fold").value();
    h.ctx.viewport(|v| {
        for (_, widgets) in v.prev_pass.widgets.layers() {
            for w in widgets {
                let id = w.id.value();
                assert!(
                    !handles.contains(&id) && id != fold,
                    "{:?} at {:?}",
                    w.id,
                    w.interact_rect
                );
            }
        }
    });
    false
}

/// The Right Dock's tabs, by name, in their order: Palette and Preview.
fn right_tabs(h: &Harness<'_, Moonglow>) -> Vec<String> {
    let bar = h.get_by_label(mg_ui::RIGHT_DOCK);
    let tab = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.role() == egui::accesskit::Role::Tab;
    let mut tabs: Vec<(f32, String)> = (bar.query_all(egui_kittest::kittest::by().predicate(tab)))
        .map(|n| (n.rect().left(), n.accesskit_node().label().unwrap_or_default()))
        .collect();
    tabs.sort_by(|a, b| a.0.total_cmp(&b.0));
    tabs.into_iter().map(|(_, name)| name).collect()
}

/// The editor area's right edge: where the Right Dock is drawn, beside it;
/// else the window's.
fn editor_right(h: &Harness<'_, Moonglow>) -> f32 {
    h.state().editor_area_rect().expect("the editor area").right()
}

/// The Right Dock follows the active docked editor: with the area's tab in
/// front it holds the Palette and the Preview; with a script's, the
/// script's Reference and Help (M4's U12); with Module Properties or the
/// manual docked in front of it, it is not drawn at all (no
/// strip, no fold button, nothing of it left), the editor area takes its
/// room, View › Right Dock is grayed and F6 passes over it; with the
/// area's tab in front again it is back as it was: as wide, and folded
/// where it was folded.
#[test]
fn the_right_dock_follows_the_active_editor() {
    let Some((mut h, area)) = follow_harness("right-dock-follows") else { return };
    // (1400 wide: under it the dock is at first its narrow 280, M3 T14.)
    h.set_size(egui::vec2(1400.0, 800.0));
    h.state_mut().settings.hide_log = false;
    right_dock_width(&mut h, 400.0);
    settle(&mut h);
    let window = h.ctx.content_rect();
    assert!(right_dock_drawn(&h));
    assert_eq!(right_tabs(&h), ["Palette", "Preview"]);
    let width = right_dock_rect(&h).width();
    assert!((width - 400.0).abs() < 1.0);
    let beside = editor_right(&h);
    assert!(beside < window.right() - 390.0);
    let script = Tab::Script(ResKey::parse("hello", ResType::NSS).unwrap());
    let others = [Tab::ModuleProperties, Tab::Manual];
    // (The script: one of the module's, made for the test.)
    {
        let ws = h.state_mut().ws.as_mut().unwrap();
        let key = ResKey::parse("hello", ResType::NSS).unwrap();
        ws.module.set(key, b"void main() { }\n".to_vec());
    }
    let keys = |h: &Harness<'_, Moonglow>| mg_ui::palette_view::arrow_keys_are(&h.ctx);
    for (i, tab) in others.iter().enumerate() {
        h.state_mut().actions.push(mg_ui::Action::OpenTab(tab.clone()));
        settle(&mut h);
        let at = h.state().dock.find_tab(tab).expect("open");
        assert!(at.surface.is_main(), "{tab:?} docked");
        assert_eq!(h.state().active_editor(), Some(tab));
        assert!(!right_dock_drawn(&h), "{tab:?} in front: no Right Dock");
        let wider = editor_right(&h) >= beside + width - 1.0;
        assert!(wider, "{tab:?}: the editor area takes the dock's room");
        // View › Right Dock grayed.
        h.get_by_label("Top Bar").get_by_label("View").click();
        settle(&mut h);
        let row = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.role() == egui::accesskit::Role::CheckBox
                && n.label().as_deref() == Some("Right Dock")
        };
        let grayed =
            h.get(egui_kittest::kittest::by().predicate(row)).accesskit_node().is_disabled();
        assert!(grayed, "{tab:?}: View › Right Dock grayed");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        // F6 and Shift+F6 pass over it.
        if i == 0 {
            let mut seen = Vec::new();
            for back in [false, false, false, true, true, true] {
                let m = if back { egui::Modifiers::SHIFT } else { egui::Modifiers::NONE };
                h.key_press_modifiers(m, egui::Key::F6);
                settle(&mut h);
                seen.push(keys(&h));
            }
            assert!(!seen.contains(&"Palette".to_string()), "F6 passed over it: {seen:?}");
            assert!(seen.contains(&"Log".to_string()), "{seen:?}");
        }
        // The area's tab in front again: the dock as it was.
        click_tab(&mut h, &Tab::Area(area));
        settle(&mut h);
        assert_eq!(h.state().active_editor(), Some(&Tab::Area(area)));
        assert!(right_dock_drawn(&h), "back with the area");
        assert!((right_dock_rect(&h).width() - width).abs() < 1.0, "as wide");
        assert_eq!(right_tabs(&h), ["Palette", "Preview"], "with both its tabs");
    }
    // A script's tab: its own Reference (its Help under the text since
    // 5.2.0), the area's palettes gone; the area's tab again, the palettes
    // back as they were.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(script.clone()));
    settle(&mut h);
    assert_eq!(h.state().active_editor(), Some(&script));
    assert!(right_dock_drawn(&h), "the script's Right Dock");
    assert_eq!(h.state().right_dock_shows(), Some(mg_ui::Panel::Reference));
    assert!(!palette_shown(h.state()));
    h.get_by_label("Reference, nwscript and includes");
    let on_right = h
        .query_all_by_label("Help")
        .filter_map(|n| n.accesskit_node().bounding_box().map(|_| n.rect()))
        .any(|r| h.state().right_dock_rect().is_some_and(|d| d.contains_rect(r)));
    assert!(!on_right, "Help not in the Right Dock");
    click_tab(&mut h, &Tab::Area(area));
    settle(&mut h);
    assert_eq!(right_tabs(&h), ["Palette", "Preview"], "the area's again");
    // Folded, it stays folded through a tab that takes it away.
    fold_palette(h.state_mut());
    settle(&mut h);
    click_tab(&mut h, &Tab::ModuleProperties);
    settle(&mut h);
    assert!(!right_dock_drawn(&h), "not even its strip");
    assert!(h.state().settings.hide_palettes, "its fold kept");
    click_tab(&mut h, &Tab::Area(area));
    settle(&mut h);
    assert!(h.query_by_label("Show the Right Dock").is_some(), "folded, as it was");
    assert_eq!(h.state().settings.right_dock_width, Some(400), "its width kept");
}

/// A floating window with the focus (a script's, in a window of its own)
/// leaves the docks as the area under it has them: floating editors keep
/// their own panes (the plan's decision 3).
#[test]
fn a_floating_window_leaves_the_right_dock_as_it_is() {
    let Some((mut h, area)) = area_ui_harness("right-dock-floating") else { return };
    let script = Tab::Script(ResKey::parse("floating", ResType::NSS).unwrap());
    {
        let ws = h.state_mut().ws.as_mut().unwrap();
        ws.module
            .set(ResKey::parse("floating", ResType::NSS).unwrap(), b"void main() {}\n".to_vec());
    }
    h.state_mut().actions.push(mg_ui::Action::OpenTab(script.clone()));
    settle(&mut h);
    let at = h.state().dock.find_tab(&script).expect("open");
    assert!(!at.surface.is_main(), "a window of its own");
    // (A click in it: its pane has the focus.)
    let pane = h.state().dock.iter_leaves().find(|(p, _)| p.surface == at.surface).unwrap().1;
    click_pos(&h, pane.rect.center());
    settle(&mut h);
    let focused = h.state().dock.focused_leaf().expect("a pane with the focus");
    assert!(!focused.surface.is_main(), "the window's");
    assert_eq!(h.state().active_editor(), Some(&Tab::Area(area)));
    assert!(palette_shown(h.state()));
    assert_eq!(right_tabs(&h), ["Palette", "Properties", "Preview"]);
}

/// Two panes in the editor area's middle, the area's on the left and a
/// tool's on the right: the Right Dock follows the one with the focus,
/// its tab in front; the area opened again (from the module tree, a link)
/// while the tool's has the focus gives its pane the focus. The tool is
/// Module Properties, which brings no Right Dock (none is drawn beside
/// it), and the Faction Editor, which brings its own panels since M4's
/// U22.
#[test]
fn the_right_dock_follows_the_pane_with_the_focus() {
    for tool in [Tab::ModuleProperties, Tab::Factions] {
        let Some((mut h, area)) = area_ui_harness("right-dock-two-panes") else { return };
        {
            let dock = &mut h.state_mut().dock;
            if let Some(at) = dock.find_tab(&tool) {
                dock.remove_tab(at);
            }
            let node = dock.find_tab(&Tab::Area(area)).unwrap().node;
            dock.main_surface_mut().split_right(node, 0.6, vec![tool.clone()]);
        }
        settle(&mut h);
        let what = format!("{tool:?}");
        let tools_own = |h: &Harness<'_, Moonglow>| match tool {
            Tab::Factions => right_tabs(h) == ["Faction", "Reaction"],
            _ => !right_dock_drawn(h),
        };
        click_tab(&mut h, &tool);
        settle(&mut h);
        assert_eq!(h.state().active_editor(), Some(&tool), "{what}");
        assert!(!palette_shown(h.state()), "{what}: the tool's pane: not the area's panels");
        assert!(tools_own(&h), "{what}: the tool's own (none, or its panels in Basic)");
        click_tab(&mut h, &Tab::Area(area));
        settle(&mut h);
        assert_eq!(h.state().active_editor(), Some(&Tab::Area(area)), "{what}");
        assert!(palette_shown(h.state()), "{what}: the area's pane: the Right Dock");
        click_tab(&mut h, &tool);
        settle(&mut h);
        assert!(tools_own(&h), "{what}: the tool's again");
        // The area opened again (from the module tree, say: it is open in
        // the other pane) is the active editor, its pane given the focus.
        h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::Area(area)));
        settle(&mut h);
        assert_eq!(h.state().active_editor(), Some(&Tab::Area(area)), "{what}");
        assert!(palette_shown(h.state()), "{what}: the area opened: the Right Dock");
    }
}

/// With the last area closed, the placeholder that says none is open
/// stands in the area's place and keeps the Right Dock, the Palette and
/// the Preview in it.
#[test]
fn the_placeholder_keeps_the_right_dock() {
    let Some((mut h, area)) = follow_harness("right-dock-placeholder") else { return };
    // (Module Properties, which the module opened with, closed too.)
    if h.state().dock.find_tab(&Tab::ModuleProperties).is_some() {
        click_tab_close(&mut h, &Tab::ModuleProperties);
        settle(&mut h);
    }
    click_tab_close(&mut h, &Tab::Area(area));
    settle(&mut h);
    assert_eq!(h.state().active_editor(), Some(&Tab::NoArea));
    assert!(palette_shown(h.state()));
    assert_eq!(right_tabs(&h), ["Palette", "Preview"]);
    h.get_by_label("Fold the Right Dock");
}

/// Tools › Palettes and Tools › Preview beside a tab that brings no
/// panels show the Right Dock all the same, on the panel asked for, both
/// tabs in it (asked for by name, they never lead nowhere), and View ›
/// Right Dock is enabled then; the area's tab brought to the front and
/// that tab again, the plain rule has it again: no Right Dock.
#[test]
fn tools_palettes_beside_a_tab_that_brings_none() {
    let Some((mut h, area)) = follow_harness("right-dock-asked") else { return };
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::ModuleProperties));
    settle(&mut h);
    assert!(!right_dock_drawn(&h));
    for (row, panel) in [("Palettes", mg_ui::Panel::Palette), ("Preview", mg_ui::Panel::Preview)] {
        menu_command(&mut h, "Tools", row);
        assert_eq!(h.state().active_editor(), Some(&Tab::ModuleProperties), "{row}");
        assert_eq!(h.state().right_dock_shows(), Some(panel), "{row}: beside Module Properties");
        assert_eq!(right_tabs(&h), ["Palette", "Preview"], "{row}: both tabs");
        h.get_by_label("Top Bar").get_by_label("View").click();
        settle(&mut h);
        let row_of = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.role() == egui::accesskit::Role::CheckBox
                && n.label().as_deref() == Some("Right Dock")
        };
        let node = h.get(egui_kittest::kittest::by().predicate(row_of));
        assert!(!node.accesskit_node().is_disabled(), "{row}: View › Right Dock enabled");
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        click_tab(&mut h, &Tab::Area(area));
        settle(&mut h);
        assert!(right_dock_drawn(&h));
        click_tab(&mut h, &Tab::ModuleProperties);
        settle(&mut h);
        assert!(!right_dock_drawn(&h), "{row}: gone again");
    }
}

/// The frame the Right Dock goes (a tab that brings no panels brought to
/// the front by a click) and the frame it comes back, step by step:
/// nothing of it is left the frame after it goes (its fold button, its
/// edge, the place of its Preview), the editor area reaching the window's
/// edge; and the frame it is drawn again its fold button stands on its tab
/// bar, inside it (M3 T14's review), and the editor area ends at its edge.
#[test]
fn nothing_of_the_right_dock_is_left_the_frame_after_it_goes() {
    let Some((mut h, area)) = follow_harness("right-dock-leftovers") else { return };
    // (A window wide enough that no width folds a dock: the test reads the
    // docks as the builder left them, M3 T14.)
    wide_window(&mut h);
    h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::ModuleProperties));
    settle(&mut h);
    click_tab(&mut h, &Tab::Area(area));
    settle(&mut h);
    let beside = editor_right(&h);
    let width = right_dock_rect(&h).width();
    // (Frame by frame: the click lands, and the dock follows at a frame.)
    let mut frames = 0;
    click_tab(&mut h, &Tab::ModuleProperties);
    while h.state().right_dock_rect().is_some() {
        // (One frame at a time: what is drawn is looked at each.)
        h.step();
        frames += 1;
        assert!(frames < 10, "the Right Dock never went");
    }
    assert!(!right_dock_drawn(&h));
    assert!(editor_right(&h) >= beside + width - 1.0, "the editor area takes the dock's room");
    click_tab(&mut h, &Tab::Area(area));
    let mut frames = 0;
    while h.state().right_dock_rect().is_none() {
        h.step();
        frames += 1;
        assert!(frames < 10, "the Right Dock never came back");
    }
    let dock = right_dock_rect(&h);
    let fold = h.get_by_label("Fold the Right Dock").rect();
    let tab = h.get_by_label(mg_ui::RIGHT_DOCK).get_by_label("Palette").rect();
    assert!(dock.contains_rect(fold), "inside the dock: {fold:?} {dock:?}");
    assert!(tab.y_range().contains(fold.center().y), "on its tab bar: {fold:?} {tab:?}");
    assert!(editor_right(&h) <= dock.left() + 0.5, "the editor area beside it");
    assert_eq!(right_tabs(&h), ["Palette", "Preview"]);
}

/// View › Hide All Panels and Show All Panels beside a tab that brings no
/// panels (the Right Dock not drawn) leave the Right Dock's fold as it
/// was, folded or not: an absent dock counts as hidden, so the Left Dock
/// and the log hidden are all hidden; and View › Right Dock, grayed then,
/// is not ticked. The area's tab in front again, the dock is as it was.
#[test]
fn hide_all_panels_leaves_an_absent_right_dock_as_it_was() {
    let Some((mut h, area)) = follow_harness("right-dock-hide-all") else { return };
    // (A window wide enough that no width folds a dock: the test reads the
    // docks as the builder left them, M3 T14.)
    wide_window(&mut h);
    let right_row = |h: &mut Harness<'_, Moonglow>| {
        h.get_by_label("Top Bar").get_by_label("View").click();
        settle(h);
        let row = |n: &egui_kittest::kittest::AccessKitNode<'_>| {
            n.role() == egui::accesskit::Role::CheckBox
                && n.label().as_deref() == Some("Right Dock")
        };
        let node = h.get(egui_kittest::kittest::by().predicate(row)).accesskit_node();
        let state = (node.is_disabled(), node.toggled() == Some(egui::accesskit::Toggled::True));
        h.key_press(egui::Key::Escape);
        settle(h);
        state
    };
    for folded in [false, true] {
        click_tab(&mut h, &Tab::Area(area));
        settle(&mut h);
        h.state_mut().settings.hide_palettes = folded;
        settle(&mut h);
        h.state_mut().actions.push(mg_ui::Action::OpenTab(Tab::ModuleProperties));
        settle(&mut h);
        assert!(!right_dock_drawn(&h), "{folded}: no Right Dock beside Module Properties");
        assert_eq!(right_row(&mut h), (true, false), "{folded}: grayed and not ticked");
        // Hide All Panels: the Left Dock and the log, the Right Dock's fold
        // left alone.
        let s = &h.state().settings;
        assert!(!s.hide_tree && !s.hide_log);
        menu_command(&mut h, "View", "Hide All Panels");
        let s = &h.state().settings;
        assert!(s.hide_tree && s.hide_log, "{folded}: hidden");
        assert_eq!(s.hide_palettes, folded, "{folded}: the Right Dock's fold as it was");
        // All hidden now (the Right Dock not drawn): Show All Panels.
        menu_command(&mut h, "View", "Show All Panels");
        let s = &h.state().settings;
        assert!(!s.hide_tree && !s.hide_log, "{folded}: shown");
        assert_eq!(s.hide_palettes, folded, "{folded}: the Right Dock's fold as it was");
        // The area's tab: the dock as it was.
        click_tab(&mut h, &Tab::Area(area));
        settle(&mut h);
        assert_eq!(h.query_by_label("Show the Right Dock").is_some(), folded, "{folded}");
        assert_eq!(h.state().right_dock_rect().is_some(), !folded, "{folded}");
        h.state_mut().actions.push(mg_ui::Action::CloseTab(Tab::ModuleProperties));
        settle(&mut h);
    }
}

/// The active editor is the new module's after a module with two panes
/// and a tool's (the second) with the focus is closed and another opened
/// whose kept tabs have their tab in front in a floating window: its
/// area's (the pane of the closed module's tool is not carried over to
/// the new one's, though the new one has a pane of that number too).
#[test]
fn the_active_editor_is_the_new_module_s_after_another_opens() {
    let Some((mut h, area)) = area_ui_harness("right-dock-two-modules") else { return };
    {
        let dock = &mut h.state_mut().dock;
        let node = dock.find_tab(&Tab::Area(area)).unwrap().node;
        dock.main_surface_mut().split_right(node, 0.6, vec![Tab::Factions]);
    }
    settle(&mut h);
    click_tab(&mut h, &Tab::Factions);
    settle(&mut h);
    assert_eq!(h.state().active_editor(), Some(&Tab::Factions));
    // The other module: the sample's, its record with its area in the
    // middle, its script split off at the right (a pane of the same
    // number as the tool's) and the Faction Editor in a window, in front.
    let dir = mg_testkit::scratch_dir("ui-right-dock-two-modules-b");
    let path = sample_module(&dir);
    let kept = dir.join("open-tabs");
    std::fs::create_dir_all(&kept).unwrap();
    let record = r#"{"panes":[
        {"place":"middle","tabs":["area:start"]},
        {"place":"split right 400","tabs":["script:hello.nss"]},
        {"place":"window","tabs":["factions"]}
    ],"front":"factions"}"#;
    std::fs::write(mg_ui::open_tabs::file(&kept, &path), record).unwrap();
    h.state_mut().open_tabs_dir = Some(kept);
    h.state_mut().actions.push(mg_ui::Action::OpenModule(path));
    settle(&mut h);
    let start = ResRef::from_str("start").unwrap();
    let hello = Tab::Script(ResKey::parse("hello", ResType::NSS).unwrap());
    let at = |h: &Harness<'_, Moonglow>, t: &Tab| h.state().dock.find_tab(t);
    assert!(at(&h, &Tab::Area(start)).is_some_and(|p| p.surface.is_main()), "its area");
    assert!(at(&h, &hello).is_some_and(|p| p.surface.is_main()), "its script beside it");
    assert!(at(&h, &Tab::Factions).is_some_and(|p| !p.surface.is_main()), "in a window");
    assert_eq!(h.state().active_editor(), Some(&Tab::Area(start)));
}

/// The wheel turning over the palette's list with the pointer resting on
/// its rows asks for no picture of each row it scrolls under the pointer
/// (M3 T14's review: one was made each frame, 8 to 12 ms a frame with
/// 8,000 rows); the pointer resting on one row a moment
/// (`palette_view::HOVER_REST`), that row's picture is asked for.
#[test]
fn a_wheel_over_the_palette_asks_for_no_pictures_of_the_rows_it_passes() {
    let Some((mut h, _)) = area_harness("right-dock-wheel-pictures") else { return };
    h.set_size(egui::vec2(1400.0, 800.0));
    {
        let p = &mut h.state_mut().palette;
        (p.tiles, p.kind, p.custom) = (false, BlueprintKind::Placeable, false);
    }
    settle(&mut h);
    expand_all_in_the_dock(&mut h);
    // (The pointer on a row's words, low in the list.)
    let row = top_row(&h);
    let at = egui::pos2(row.left() + 20.0, palette_bottom(&h) - 120.0);
    h.hover_at(at);
    let before = h.state().thumbnails.asked();
    // (One step for each turn of the wheel: the list scrolls under the
    // resting pointer every frame.)
    for _ in 0..40 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -30.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    }
    let during = h.state().thumbnails.asked() - before;
    assert_eq!(during, 0, "pictures asked for as the list scrolled");
    // Resting: the row under the pointer's picture, once.
    let started = std::time::Instant::now();
    while h.state().thumbnails.asked() == before {
        assert!(started.elapsed().as_secs() < 10, "never: the rested row's picture");
        h.step();
    }
    assert_eq!(h.state().thumbnails.asked() - before, 1, "the one row's");
}

/// The pointer resting on a palette row: its picture is asked for after a
/// short rest, before the row's tooltip opens (egui's tooltip delay), so
/// that the tooltip does not open without its picture and then grow (M3
/// T14's second review: it was asked for only after the tooltip's whole
/// delay).
#[test]
fn a_rested_row_s_picture_is_asked_for_before_its_tooltip_opens() {
    let Some((mut h, _)) = area_harness("right-dock-rest-picture") else { return };
    h.set_size(egui::vec2(1400.0, 800.0));
    {
        let p = &mut h.state_mut().palette;
        (p.tiles, p.kind, p.custom) = (false, BlueprintKind::Placeable, false);
    }
    settle(&mut h);
    expand_all_in_the_dock(&mut h);
    let row = top_row(&h);
    let at = egui::pos2(row.left() + 20.0, palette_bottom(&h) - 120.0);
    let tooltip_shown = |h: &Harness<'_, Moonglow>| {
        h.ctx.memory(|m| {
            m.areas().visible_layer_ids().iter().any(|l| l.order == egui::Order::Tooltip)
        })
    };
    let before = h.state().thumbnails.asked();
    h.hover_at(at);
    h.step();
    let rested = h.ctx.input(|i| i.time);
    let delay = f64::from(h.ctx.global_style().interaction.tooltip_delay);
    let started = std::time::Instant::now();
    while h.state().thumbnails.asked() == before {
        assert!(started.elapsed().as_secs() < 10, "never: the rested row's picture");
        assert!(!tooltip_shown(&h), "the tooltip open before the picture was asked for");
        h.step();
    }
    let after = h.ctx.input(|i| i.time) - rested;
    assert!(after < delay, "asked for {after:.3} s after the rest, the tooltip's delay {delay}");
    assert!(!tooltip_shown(&h), "asked for before the tooltip opened");
}
