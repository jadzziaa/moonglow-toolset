//! Triggers' outlines as Aurora saves them, against Moonglow's rules
//! (`mg_module::instances::outline_order`, `mg_module::ground`, Verify's
//! `transition-hidden`), in the oracle's `transition-triggers/` captures
//! of 2026-11-12 (`tools/aurora/capture_transition_triggers.py`): the
//! point-order probes and every other trigger Aurora painted (`04-base`,
//! `05-concave`) and the session's last module (`23-r-both-onto-linked`).
//!
//! - Aurora's saved outline, fed in any rotation and reversed, comes out
//!   of Moonglow's ordering as Aurora saved it: counterclockwise from its
//!   point of smallest X (of two at the same X, the one clicked first:
//!   rotations that click another of them first are left out).
//! - Redraw Polygon (`35` to `36`, and `encounter-redraw/`, 2026-12-05):
//!   triggers and encounters alike put down at height 0 on the first
//!   click, in that order.
//! - Each point Aurora painted is 0.025 above the ground under it, by
//!   Verify's reading of the ground (`mg_module::ground`, walkable faces
//!   alone) and by the area view's (`mg_area::walk::Ground`, every face),
//!   which agree where both have ground; so Verify says nothing of
//!   Aurora's own transitions.

use mg_core::ResType;
use mg_gff::Struct;
use mg_module::Module;
use mg_module::instances::{OUTLINE_LIFT, outline_order, signed_area, trigger_xy};
use mg_resman::{GameInstall, ResKey};
use mg_testkit::{aurora_capture, corpus};

/// The captures compared.
const CAPTURES: [&str; 3] = [
    "transition-triggers/04-base.mod",
    "transition-triggers/05-concave.mod",
    "transition-triggers/23-r-both-onto-linked.mod",
];

/// Every trigger of the module's areas: the area, its tag and its struct.
fn triggers(m: &Module) -> Vec<(String, String, Struct)> {
    let mut out = Vec::new();
    for area in m.areas().unwrap() {
        let Some(Ok(git)) = m.gff(&ResKey::new(area, ResType::GIT)) else { continue };
        for t in git.root.list("TriggerList").unwrap_or(&[]) {
            let tag = String::from_utf8_lossy(t.string("Tag").unwrap_or_default()).into_owned();
            out.push((area.to_string(), tag, t.clone()));
        }
    }
    out
}

#[test]
fn aurora_s_outlines_come_out_of_moonglow_s_order_as_saved() {
    let mut compared = 0;
    for name in CAPTURES {
        let m = Module::open(&aurora_capture!(name)).unwrap();
        for (area, tag, t) in triggers(&m) {
            let saved = trigger_xy(t.list("Geometry").unwrap_or(&[]));
            let what = format!("{name}: {area} {tag}");
            assert!(saved.len() >= 3, "{what}: {saved:?}");
            assert!(signed_area(&saved) > 0.0, "{what}: counterclockwise");
            let n = saved.len();
            // (Of points at the same smallest X, Aurora starts at the one
            // clicked first: click orders with another of them before its
            // first are not ones it could have saved this way.)
            let least = saved.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
            let tied: Vec<usize> = (1..n).filter(|&i| saved[i][0] == least).collect();
            for turn in 0..n {
                for reversed in [false, true] {
                    // (The clicks: Aurora's points from `turn` on, or
                    // those backwards.)
                    let mut clicks: Vec<usize> = (0..n).map(|i| (i + turn) % n).collect();
                    if reversed {
                        clicks.reverse();
                    }
                    let at = |k: usize| clicks.iter().position(|&i| i == k);
                    if tied.iter().any(|&k| at(k) < at(0)) {
                        continue;
                    }
                    let fed: Vec<[f32; 2]> = clicks.iter().map(|&i| saved[i]).collect();
                    let back: Vec<usize> = outline_order(&fed).iter().map(|&i| clicks[i]).collect();
                    let want: Vec<usize> = (0..n).collect();
                    assert_eq!(back, want, "{what}, from point {turn}, reversed {reversed}");
                }
            }
            compared += 1;
        }
    }
    // (04 has 20 triggers, 05 21 and 23 25: the probes, the linked ones
    // and those of the other tests.)
    assert!(compared >= 60, "{compared} triggers");
}

#[test]
fn aurora_s_painted_points_are_on_the_ground_as_verify_reads_it() {
    let root = corpus!();
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let (mut points, mut off_walkable) = (0, 0);
    for name in CAPTURES {
        let m = Module::open(&aurora_capture!(name)).unwrap();
        let mut grounds = mg_module::ground::Grounds::default();
        for area in m.areas().unwrap() {
            let Some(Ok(git)) = m.gff(&ResKey::new(area, ResType::GIT)) else { continue };
            let Some(Ok(are)) = m.gff(&ResKey::new(area, ResType::ARE)) else { continue };
            let ours = grounds.of(&game.resman, &m, area).expect("the area's ground");
            let set = mg_area::tileset(&game, are.root.resref("Tileset").unwrap()).unwrap();
            let model = mg_area::AreaModel::read(&game, &are.root, &git.root, Some(&set));
            let view = mg_area::walk::Ground::new(&game, &model);
            for t in git.root.list("TriggerList").unwrap_or(&[]) {
                let tag = String::from_utf8_lossy(t.string("Tag").unwrap_or_default()).into_owned();
                let f = |s: &Struct, l: &str| s.float(l).unwrap_or(0.0);
                let at = [f(t, "XPosition"), f(t, "YPosition"), f(t, "ZPosition")];
                for (i, p) in t.list("Geometry").unwrap_or(&[]).iter().enumerate() {
                    let (x, y) = (at[0] + f(p, "PointX"), at[1] + f(p, "PointY"));
                    let z = at[2] + f(p, "PointZ");
                    let what = format!("{name}: {area} {tag} point {i} ({x}, {y}, {z})");
                    let theirs = view.height(glam::Vec2::new(x, y), z);
                    let mine = ours.height(x, y, z);
                    // (Verify takes walkable faces alone for ground; the
                    // area view, as Aurora painting, every face: beta's
                    // TT_B3 has a corner on a non-walkable one.)
                    let Some(under) = mine else {
                        assert!(theirs.is_some(), "{what}: no ground at all");
                        off_walkable += 1;
                        continue;
                    };
                    let theirs = theirs.expect("the area view's ground");
                    assert!((under - theirs).abs() < 1e-3, "{what}: {under} {theirs}");
                    assert!((z - under - OUTLINE_LIFT).abs() < 0.01, "{what}: ground {under}");
                    points += 1;
                }
            }
        }
    }
    assert!(points >= 200 && off_walkable <= points / 20, "{points} points, {off_walkable} off");
    // And Verify finds none of Aurora's transitions hidden.
    for name in CAPTURES {
        let m = Module::open(&aurora_capture!(name)).unwrap();
        let tlk = mg_module::doctor::TalkTables::default();
        let found = mg_module::doctor::examine(&m, &game.resman, tlk);
        let hidden: Vec<_> = found.iter().filter(|f| f.check == "transition-hidden").collect();
        assert!(hidden.is_empty(), "{name}: {hidden:#?}");
    }
}

/// Aurora's own triggers left off the ground (round two's captures): its
/// paste (the copy as high in the air as the ground is, `33` on gamma's
/// hill, `37` into beta), the ground raised under unmoved ones (`38`) and
/// lowered under one (`40`). Verify says those left at another level, all
/// their points more than 1 m off (`TRANSITION_OFF_GROUND`; nearer, the
/// client's answer depends on the place), and once their fixes are made,
/// as the window or `mg verify --fix transition-hidden` makes them, finds
/// none. By its nearest point to the ground:
/// - `33`: gamma's pasted copy, 4.76 m above: said.
/// - `37`: beta's pasted copy, 5.02 m above: said.
/// - `38`: beta's copy of `37`, 5.02 above: said. Gamma's three on the
///   raised hill, 0.21 and 0.55 below and 0.48 above: not said (within
///   1 m; the client was not read on them).
/// - `40`: beta's copy, 5.02 above, and gamma's on the lowered ground,
///   1.36 above: said. Gamma's three of `38`: not said, as there.
#[test]
fn aurora_s_triggers_left_off_the_ground_are_found_and_fixed() {
    let root = corpus!();
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let hidden = |m: &Module| -> Vec<mg_module::doctor::Finding> {
        let tlk = mg_module::doctor::TalkTables::default();
        let found = mg_module::doctor::examine(m, &game.resman, tlk);
        found.into_iter().filter(|f| f.check == "transition-hidden").collect()
    };
    // Before: the six painted on gamma, on the ground.
    let painted = Module::open(&aurora_capture!("transition-triggers/26-r2-painted.mod")).unwrap();
    assert!(hidden(&painted).is_empty(), "painted: {:#?}", hidden(&painted));
    // (Each capture: how many Verify says are left at another level, and
    // the area of the one its step left there.)
    for (name, count, area) in [
        ("transition-triggers/33-r2-c-paste-hill.mod", 1, "gamma"),
        ("transition-triggers/37-r2-c-paste-beta.mod", 1, "beta"),
        ("transition-triggers/38-r2-d-raise.mod", 1, "beta"),
        ("transition-triggers/40-r2-d-lower.mod", 2, "gamma"),
    ] {
        let m = Module::open(&aurora_capture!(name)).unwrap();
        let found = hidden(&m);
        assert_eq!(found.len(), count, "{name}: {found:#?}");
        assert!(
            found.iter().all(|f| f.message.contains("left at another level, which the game may"))
        );
        let here = found.iter().filter(|f| f.at.starts_with(&format!("{area} › "))).count();
        assert!(here >= 1, "{name}: one in {area}");
        // Fixed, each as Verify's window makes it: none left.
        let fixed = mg_edit::fix::attach_on(&m, Some(&game.resman), found, &[]);
        let mut guard = mg_edit::fix::Guard::new(&m, fixed.iter().filter_map(|f| f.fix.as_ref()));
        let mut ws = mg_edit::Workspace::new(m);
        for fix in fixed.iter().map(|f| f.fix.as_ref().expect("a fix")) {
            let now = guard.check(&mut ws, fix).unwrap();
            ws.apply(now.command()).unwrap();
            guard.made(&mut ws, fix);
        }
        ws.flush().unwrap();
        assert!(hidden(&ws.module).is_empty(), "{name}: fixed");
    }
}

/// Redraw Polygon in Aurora, triggers and encounters alike: the object is
/// put down at height 0 on the first click, its points written relative
/// to it, 0.025 above the ground under each, counterclockwise from the
/// point of smallest X, of two at the same X the one clicked first
/// (Moonglow's `outline_order`, fed the clicks in Aurora's order where it
/// is known, gives them back as saved). The captures:
/// `transition-triggers/35` to `36` (gamma's pasted copy, at 5.53 m on
/// the hill, redrawn from (2, 20)); `encounter-redraw/00-raised` to
/// `01-redrawn` (2026-12-05; the encounters `ENC_HALF` at height 0.5,
/// redrawn clockwise from (18, 17), and `ENC_TWO` at height 2,
/// counterclockwise from (30, 13), on ground 5 m up, each with its third
/// and fourth clicks at the same X), and `02-triggers` to
/// `04-triggers-tied` (the triggers `TRG_TWO`, counterclockwise from
/// (14, 22.6), its third and fourth clicks at the same X, and `TRG_ONE`,
/// counterclockwise from (10, 17.2), its first and second).
#[test]
fn aurora_s_redraw_polygon_puts_the_object_down_on_its_first_click() {
    let root = corpus!();
    let game = crate::shared_game::open_install(&GameInstall::new(&root, None, "en"));
    let f = |s: &Struct, l: &str| s.float(l).unwrap_or(0.0);
    const TRIGGER: (&str, [&str; 3]) = ("TriggerList", ["PointX", "PointY", "PointZ"]);
    const ENCOUNTER: (&str, [&str; 3]) = ("Encounter List", ["X", "Y", "Z"]);
    // (Capture and the one before it, the list and the point's labels, the
    // tag (the last of the list when empty), the height before, the first
    // click, and the saved points in the order clicked where known.)
    type Case<'a> =
        (&'a str, &'a str, (&'a str, [&'a str; 3]), &'a str, f32, (f32, f32), &'a [usize]);
    let (tt36, tt35) =
        ("transition-triggers/36-r2-e-redraw.mod", "transition-triggers/35-r2-c-paste-dragged.mod");
    let (er1, er0) = ("encounter-redraw/01-redrawn.mod", "encounter-redraw/00-raised.mod");
    let (er4, er2) = ("encounter-redraw/04-triggers-tied.mod", "encounter-redraw/02-triggers.mod");
    let cases: [Case<'_>; 5] = [
        (tt36, tt35, TRIGGER, "", 5.53, (2.0, 20.0), &[]),
        (er1, er0, ENCOUNTER, "ENC_HALF", 0.5, (18.0, 17.0), &[2, 1, 0, 3]),
        (er1, er0, ENCOUNTER, "ENC_TWO", 2.0, (30.0, 13.0), &[2, 3, 0, 1]),
        (er4, er2, TRIGGER, "TRG_TWO", 0.0, (13.97, 22.58), &[2, 3, 0, 1]),
        (er4, er2, TRIGGER, "TRG_ONE", 0.0, (10.0, 17.17), &[0, 1, 2, 3]),
    ];
    let pick = |m: &Module, list: &str, tag: &str| -> Option<(mg_core::ResRef, Struct)> {
        let mut found = None;
        for area in m.areas().unwrap() {
            let Some(Ok(git)) = m.gff(&ResKey::new(area, ResType::GIT)) else { continue };
            for o in git.root.list(list).unwrap_or(&[]) {
                if tag.is_empty() || o.string("Tag").unwrap_or_default() == tag.as_bytes() {
                    found = Some((area, o.clone()));
                }
            }
        }
        found
    };
    for (name, before, (list, [lx, ly, lz]), tag, was, (cx, cy), clicked) in cases {
        let what = format!("{name}: {list} {tag}");
        let (_, old) = pick(&Module::open(&aurora_capture!(before)).unwrap(), list, tag).unwrap();
        assert!((f(&old, "ZPosition") - was).abs() < 0.01, "{what}: at {was} before");
        let m = Module::open(&aurora_capture!(name)).unwrap();
        let (area, o) = pick(&m, list, tag).expect("the redrawn object");
        assert_eq!(o.float("ZPosition"), Some(0.0), "{what}: put down at 0");
        let at = (f(&o, "XPosition"), f(&o, "YPosition"));
        let near = (at.0 - cx).abs() < 0.1 && (at.1 - cy).abs() < 0.1;
        assert!(near, "{what}: on the first click ({cx}, {cy}): {at:?}");
        let points = o.list("Geometry").unwrap();
        let xy: Vec<[f32; 2]> = points.iter().map(|p| [f(p, lx), f(p, ly)]).collect();
        assert!(xy.iter().any(|p| p[0].abs() < 1e-3 && p[1].abs() < 1e-3), "{what}: {xy:?}");
        assert!(signed_area(&xy) > 0.0, "{what}: counterclockwise {xy:?}");
        let identity: Vec<usize> = (0..xy.len()).collect();
        assert_eq!(outline_order(&xy), identity, "{what}: in order {xy:?}");
        if !clicked.is_empty() {
            let fed: Vec<[f32; 2]> = clicked.iter().map(|&i| xy[i]).collect();
            let back: Vec<usize> = outline_order(&fed).iter().map(|&k| clicked[k]).collect();
            assert_eq!(back, identity, "{what}: the clicks come out as saved {xy:?}");
            assert!(fed[0][0].abs() < 1e-3 && fed[0][1].abs() < 1e-3, "{what}: first (0, 0)");
        }
        let are = m.gff(&ResKey::new(area, ResType::ARE)).unwrap().unwrap();
        let git = m.gff(&ResKey::new(area, ResType::GIT)).unwrap().unwrap();
        let set = mg_area::tileset(&game, are.root.resref("Tileset").unwrap()).unwrap();
        let model = mg_area::AreaModel::read(&game, &are.root, &git.root, Some(&set));
        let view = mg_area::walk::Ground::new(&game, &model);
        for p in points {
            let (x, y, z) = (at.0 + f(p, lx), at.1 + f(p, ly), f(p, lz));
            let under = view.height(glam::Vec2::new(x, y), z).expect("ground");
            assert!((z - under - OUTLINE_LIFT).abs() < 0.01, "{what}: ({x}, {y}, {z}) {under}");
        }
    }
}
