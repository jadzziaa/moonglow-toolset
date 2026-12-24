//! Native drops use the receiving window's point. Ordinary pointer events
//! can stop as soon as a drag starts.
use crate::common::*;
use crate::modules::drop_files;
use mg_ui::hak_view as hv;
use std::{fs, path::Path};

type H = Harness<'static, Moonglow>;

pub(super) fn point(ctx: &egui::Context, at: Option<egui::Pos2>) {
    let key = egui::Id::unique(("moonglow.file-drop", ctx.viewport_id()));
    ctx.data_mut(|d| match at {
        Some(pos) => {
            d.insert_temp(key, pos);
        }
        None => d.remove::<egui::Pos2>(key),
    });
}

pub(super) fn center(h: &H, id: u32) -> egui::Pos2 {
    let dock = &h.state().dock;
    let at = dock.find_tab(&Tab::Hak(id)).unwrap();
    let leaf = dock.leaf(at.node_path()).unwrap();
    assert_eq!(at.tab, leaf.active);
    leaf.viewport.center()
}

fn hover(h: &mut H, path: &Path, at: egui::Pos2) {
    point(&h.ctx, Some(at));
    h.input_mut().hovered_files =
        vec![egui::HoveredFile { path: Some(path.to_owned()), ..Default::default() }];
    h.step();
}

fn shot(h: &mut H, name: &str) {
    if std::env::var_os("MG_SHOT").is_some() {
        mg_testkit::gpu::hold();
        h.render().unwrap().save(mg_testkit::test_output().join(format!("{name}.png"))).unwrap();
    }
}

fn archive(dir: &Path, name: &str) -> std::path::PathBuf {
    let path = dir.join(name);
    let mut hak = mg_erf::ErfWriter::new(*b"HAK ");
    hak.add(ResRef::from_str("original").unwrap(), ResType::TXI, b"mipmap 1\n".to_vec()).unwrap();
    fs::write(&path, hak.to_bytes().unwrap()).unwrap();
    path
}

#[test]
fn loose_files_use_add_files_with_or_without_a_module() {
    for mode in MODES {
        for saved in [false, true] {
            for module in [false, true] {
                let dir =
                    mg_testkit::scratch_dir(&mode.dir(&format!("ui-drop-hak-{saved}-{module}")));
                let mut app = app_in(mode, vec![]);
                app.settings.no_last_area = true;
                if module {
                    app.open_module(&sample_module(&dir));
                    let ws = app.ws.as_mut().unwrap();
                    ws.module.set(ResKey::from_filename("mine.txi").unwrap(), b"mine".to_vec());
                }
                let mut h = harness(app, 1600., 940.);
                settle(&mut h);
                let path = archive(&dir, "castle.hak");
                let original = fs::read(&path).unwrap();
                if saved {
                    hv::open_at(h.state_mut(), &path).unwrap();
                } else {
                    hv::new_hak(h.state_mut());
                }
                settle(&mut h);
                let id = h.state().haks[0].id;
                let at = if module && !saved {
                    h.state().tab_rect(&Tab::Hak(id)).unwrap().center()
                } else {
                    center(&h, id)
                };
                let files = ["mist.txi", "mist.mdl", "mist.ncs"].map(|n| dir.join(n));
                let bytes = [
                    b"blending additive\n".as_slice(),
                    crate::hak_panels::BOX_MDL.as_bytes(),
                    b"NCS V1.0",
                ];
                for (p, data) in files.iter().zip(bytes) {
                    fs::write(p, data).unwrap();
                }
                // The last pointer event was over the menu, far from the hak.
                h.hover_at(egui::pos2(4., 4.));
                settle(&mut h);
                hover(&mut h, &files[0], at);
                let photo = module && saved && !mode.tabs();
                if photo {
                    shot(&mut h, "hak-hover");
                }
                drop_files(&mut h, &files);
                if photo {
                    shot(&mut h, "hak-added");
                }
                assert!(h.state().import.is_none());
                let hak = &h.state().haks[0].hak;
                assert_eq!(
                    hak.items().len(),
                    usize::from(saved) + 3,
                    "{mode:?} {saved} {module} {:?}",
                    h.state().log.entries
                );
                for (p, data) in files.iter().zip(bytes) {
                    let key =
                        ResKey::from_filename(p.file_name().unwrap().to_str().unwrap()).unwrap();
                    assert_eq!(hak.data(key).unwrap(), data);
                }
                h.hover_at(at);
                settle(&mut h);
                h.state_mut().actions.push(mg_ui::Action::Undo);
                settle(&mut h);
                let hak = &h.state().haks[0].hak;
                assert_eq!(hak.items().len(), usize::from(saved));
                assert_eq!(hak.is_dirty(), !saved);
                assert!(hak.undo_label().is_none());
                h.state_mut().actions.push(mg_ui::Action::Redo);
                settle(&mut h);
                assert_eq!(h.state().haks[0].hak.items().len(), usize::from(saved) + 3);
                assert_eq!(fs::read(&path).unwrap(), original);
                if let Some(ws) = &h.state().ws {
                    assert!(ws.module.is_dirty() && ws.can_undo().is_none());
                    assert!(!ws.module.contains(&ResKey::from_filename("mist.mdl").unwrap()));
                }
            }
        }
    }
}

#[test]
fn conflicts_and_refusals_stay_with_the_target() {
    let dir = mg_testkit::scratch_dir("ui-drop-hak-conflicts");
    let mut app = app_in(Mode::Tabs, vec![]);
    app.settings.no_last_area = true;
    app.open_module(&sample_module(&dir));
    app.actions.push(mg_ui::Action::Apply(mg_edit::Command::new(
        "A table",
        vec![mg_edit::Edit::SetResource {
            key: ResKey::from_filename("other.2da").unwrap(),
            data: Some(b"2DA V2.0\n\n   A\n".to_vec()),
        }],
    )));
    let id = hv::open_at(&mut app, &archive(&dir, "castle.hak")).unwrap();
    let mut h = harness(app, 1300., 850.);
    settle(&mut h);
    point(&h.ctx, Some(center(&h, id)));
    let files = ["original.txi", "new.txi", "invalid name.txi"].map(|n| dir.join(n));
    for p in &files {
        fs::write(p, "changed").unwrap();
    }
    let key = ResKey::from_filename("original.txi").unwrap();
    for action in ["Cancel", "Skip Those", "Replace 1"] {
        drop_files(&mut h, &files);
        h.get_by_label("Files Already in the Hak");
        drop_files(&mut h, &files[1..2]);
        assert_eq!(h.state().haks[0].hak.items().len(), 1, "second drop blocked");
        h.get_all_by_label(action).last().unwrap().click();
        settle(&mut h);
        let hak = &h.state().haks[0].hak;
        assert_eq!(
            hak.data(key).unwrap(),
            if action == "Replace 1" { b"changed".as_slice() } else { b"mipmap 1\n" }
        );
        if action != "Cancel" {
            assert_eq!(hak.items().len(), 2);
            // The completed batch owns Top Bar Undo even after the
            // replacement dialog took the last click.
            let label = h.state().tab_rect(&Tab::Hak(id)).unwrap().center();
            h.hover_at(label);
            settle(&mut h);
            tool(&h, "Undo").click();
            settle(&mut h);
            assert_eq!(
                h.state().ws.as_ref().unwrap().can_undo(),
                Some("A table"),
                "module after {action}"
            );
            assert_eq!(h.state().haks[0].hak.items().len(), 1, "hak after {action}");
            let summary = if action == "Skip Those" {
                "Added 1 file"
            } else {
                "Added 1 file and replaced 1 file"
            };
            assert!(h.state().log.entries.iter().any(|(_, s)| s == summary));
            assert!(h.state().log.entries.iter().any(|(_, s)| s.contains("invalid name.txi")));
        }
        assert!(!h.state().haks[0].hak.is_dirty());
        assert!(h.state().import.is_none());
    }
}

#[test]
fn missing_drop_position_never_uses_the_pointer_or_last_hover() {
    let dir = mg_testkit::scratch_dir("ui-drop-hak-unknown");
    let mut app = app_in(Mode::Tabs, vec![]);
    app.open_module(&sample_module(&dir));
    hv::new_hak(&mut app);
    let mut h = harness(app, 1300., 850.);
    settle(&mut h);
    let id = h.state().haks[0].id;
    let at = center(&h, id);
    h.hover_at(at);
    settle(&mut h);
    let files = [dir.join("rain.txi")];
    fs::write(&files[0], "rain").unwrap();
    for action in ["Cancel", "Import into sample.mod", "Add to New hak"] {
        hover(&mut h, &files[0], at);
        point(&h.ctx, None);
        drop_files(&mut h, &files);
        h.get_by_label("Add Dropped Files");
        assert!(h.state().import.is_none() && h.state().haks[0].hak.items().is_empty());
        if action == "Cancel" {
            shot(&mut h, "hak-choice");
            h.key_press(egui::Key::Escape);
            settle(&mut h);
            continue;
        }
        h.get_by_label_contains(action).click();
        settle(&mut h);
        h.get_by_label("Continue").click();
        settle(&mut h);
        if action.starts_with("Import") {
            assert!(h.state().import.is_some() && h.state().haks[0].hak.items().is_empty());
            h.key_press(egui::Key::Escape);
            settle(&mut h);
        }
    }
    assert_eq!(h.state().haks[0].hak.items().len(), 1);
    assert!(h.state().import.is_none());
}

#[test]
fn only_the_exposed_hak_at_the_drop_point_gets_the_files() {
    let dir = mg_testkit::scratch_dir("ui-drop-hak-split");
    let mut app = app_in(Mode::Tabs, vec![]);
    app.open_module(&sample_module(&dir));
    let mut h = harness(app, 1600., 940.);
    settle(&mut h);
    let left = hv::open_at(h.state_mut(), &archive(&dir, "left.hak")).unwrap();
    let right = hv::open_at(h.state_mut(), &archive(&dir, "right.hak")).unwrap();
    settle(&mut h);
    let files = [dir.join("rain.txi")];
    fs::write(&files[0], "rain").unwrap();
    let mut dock = egui_dock::DockState::new(vec![Tab::Hak(left)]);
    dock.main_surface_mut().split_right(egui_dock::NodeIndex::root(), 0.5, vec![Tab::Hak(right)]);
    h.state_mut().dock = dock;
    settle(&mut h);
    let start = center(&h, left);
    let end = center(&h, right);
    hover(&mut h, &files[0], start);
    hover(&mut h, &files[0], end);
    shot(&mut h, "hak-split");
    drop_files(&mut h, &files);
    let sizes = |h: &H| h.state().haks.iter().map(|d| d.hak.items().len()).collect::<Vec<_>>();
    assert_eq!(sizes(&h), [1, 2]);

    // The docked hak lies directly below a floating one. Then a non-hak
    // tab of that same window covers both.
    let mut dock = egui_dock::DockState::new(vec![Tab::Hak(left)]);
    let floating = dock.add_window(vec![Tab::Hak(right), Tab::ModuleProperties]);
    dock.get_window_state_mut(floating)
        .unwrap()
        .set_position(egui::pos2(320., 125.))
        .set_size(egui::vec2(900., 550.));
    h.state_mut().dock = dock;
    settle(&mut h);
    let at = center(&h, right);
    let under = h.state().dock.iter_leaves().find(|(p, _)| p.surface.is_main()).unwrap().1.viewport;
    assert!(under.contains(at));
    let snow = [dir.join("snow.txi")];
    fs::write(&snow[0], "snow").unwrap();
    point(&h.ctx, Some(at));
    drop_files(&mut h, &snow);
    assert_eq!(sizes(&h), [1, 3]);
    let dock = &mut h.state_mut().dock;
    dock.set_active_tab(dock.find_tab(&Tab::ModuleProperties).unwrap()).unwrap();
    settle(&mut h);
    drop_files(&mut h, &files);
    assert_eq!(sizes(&h), [1, 3]);
    h.get_by_label("Import Resources");
    h.key_press(egui::Key::Escape);
    settle(&mut h);

    // A closed editor cannot redirect its batch to a different document.
    let at = under.left_center() + egui::vec2(8., 0.);
    hover(&mut h, &files[0], at);
    h.state_mut().run(mg_ui::Action::CloseTabs(vec![Tab::Hak(left)]));
    drop_files(&mut h, &files);
    assert!(h.state().import.is_none());
    assert_eq!(sizes(&h), [3]);
}

#[test]
fn folders_and_archives_keep_their_routes_over_a_hak() {
    let dir = mg_testkit::scratch_dir("ui-drop-hak-archive");
    let mut app = app_in(Mode::Tabs, vec![]);
    app.open_module(&sample_module(&dir));
    hv::new_hak(&mut app);
    let mut h = harness(app, 1300., 850.);
    settle(&mut h);
    point(&h.ctx, Some(center(&h, h.state().haks[0].id)));
    let folder = dir.join("files");
    fs::create_dir(&folder).unwrap();
    let file = folder.join("rain.txi");
    fs::write(&file, "rain").unwrap();
    let erf = archive(&dir, "resources.erf");
    for paths in [vec![folder], vec![erf.clone(), file], vec![erf]] {
        drop_files(&mut h, &paths);
        let imported = h.state().import.as_ref().unwrap();
        assert_eq!(imported.archive, paths.len() == 1 && paths[0].is_file());
        assert_eq!(imported.resources.len(), 1);
        h.key_press(egui::Key::Escape);
        settle(&mut h);
    }
    drop_files(&mut h, &[archive(&dir, "more.hak")]);
    assert_eq!(h.state().haks.len(), 2);
    assert!(h.state().haks[0].hak.items().is_empty());
}

#[test]
fn a_job_or_a_cancelled_choice_cannot_leak_a_drop() {
    let dir = mg_testkit::scratch_dir("ui-drop-hak-busy");
    let mut app = app_in(Mode::Tabs, vec![]);
    hv::new_hak(&mut app);
    let mut h = harness(app, 1200., 800.);
    settle(&mut h);
    let file = dir.join("frost.txi");
    fs::write(&file, "frost").unwrap();
    point(&h.ctx, Some(center(&h, h.state().haks[0].id)));
    let (send, recv) = std::sync::mpsc::channel();
    h.state_mut().start_job_for_tests("Held", move |_| {
        let _ = recv.recv();
    });
    h.input_mut()
        .dropped_files
        .push(std::sync::Arc::new(crate::modules::DroppedFile(file.clone())));
    h.step();
    send.send(()).unwrap();
    settle(&mut h);
    assert!(h.state().haks[0].hak.items().is_empty());
    point(&h.ctx, None);
    drop_files(&mut h, &[file]);
    h.get_by_label("Add Dropped Files");
    assert!(h.query_by_label_contains("Import into").is_none());
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    assert!(h.state().haks[0].hak.items().is_empty());
}
