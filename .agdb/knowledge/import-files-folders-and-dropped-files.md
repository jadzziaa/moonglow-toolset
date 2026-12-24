---
type: Decision
title: "Import files, folders and dropped files"
description: "How the native drop position selects a hak or module, how to test it, and which files follow the ERF import plan."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-24T17:48:22Z }
touches: [crates/mg-ui/src/transfer/drops.rs, crates/mg-ui/src/transfer.rs, crates/mg-module/src/transfer.rs, "crates/mg-ui/src/hak_view.rs:finish_add", "crates/mg-module/src/hak_edit.rs:Hak::add_files", "vendor/eframe/src/native/wgpu_integration.rs:file_drag_position", "vendor/winit/src/window.rs:FileDrag", "vendor/winit/src/platform_impl/linux/x11/dnd.rs:FileRequests", "vendor/winit/src/platform_impl/linux/x11/mod.rs:EventLoop::poll_events_with_timeout", "crates/mg-ui/src/dock_look.rs:Moonglow::doc_tab_parts", "crates/mg-ui/src/side_doc.rs:Moonglow::local_undo_target", "crates/mg-ui/tests/app/shell.rs:undo_on_the_top_bar_is_the_active_editor_s", crates/mg-ui/tests/app/hak_drops.rs]
asks:
  - "How do file drops choose the hak editor or the module, including in a desktop window?"
  - "Why does a native file drag have no hover position, or do nothing on Wayland?"
  - How can I test dropped files in egui without moving the mouse?
  - "Which files does Import Files refuse, and does an ERF’s module.ifo still import?"
  - How does importing an NSS without an NCS compile in one Undo step?
fingerprint: v3-7b0100a654ffdb3e.fb015519336246f5.1ac845c35cde694e/703c95d660029226/847803f89b035417.8f22a5013b96ff7e.8571db84d5f2a90f.4178ab42c2b65be9.bece94d8398eb043/c054a001d0bf162d/0f2d49838d3a1f08.a5556a63e083349a/a36dd75f03d0f55e/a93320789c20ce05.5c3f3f6a7c3ab2a2/40d61a20e1c783e8/a4bdd085a4343235.eb22437c3701e142.c71232c8bd0f408c.b13638435a544a34.cac81e8c8e7f59a4.00a243a62ea9e2fb
created: 2026-11-03
author: August
---
For a loose resource drop, use the receiving viewport's current visible panes. Match the top layer and the clipped pane or its visible active tab label at release. Ctrl+Z over that label belongs to the same hak. Capture the editor body under the pointer for Top Bar Undo before handling label hover. This keeps crossing a label from changing the target. A hak uses `hak_view::add`, including the replacement prompt and one Undo for the batch. Set the working editor in `finish_add` once the edit succeeds, because clicking Replace or Skip Those can reset it. Do not approximate this with module import. Folders and archives keep the `dropped_to` routes. If a hak is visible and the position is unknown, offer an explicit destination. Keep each pending choice tied to its viewport and document IDs. When a detached editor sends an import to the main window, restore that window and release the child's dialog focus. If the dropped archive already has a desktop editor, keep it in that window.

The file manager can grab the mouse. `CursorLeft` may be the last ordinary pointer event. On X11 the last `XdndPosition` supplies the point. Test the first position after `XdndEnter` with the harness repaint loop off. The display can deliver a client message without waking the socket. A single bounded queue check during a drag avoids waiting for unrelated window input. The filename reply can follow the drop or cancellation. Two requests with the same timestamp can overlap, so keep their X properties separate. Windows supplies POINTL by value. On macOS use the flipped content view. The patched eframe WGPU path converts client pixels including zoom for each viewport. Native Wayland lacks file drops in winit 0.30.13. An empty WAYLAND_DISPLAY selects X11.

For egui 0.37 tests, push an Arc that implements `DroppedFile` into `h.input_mut().dropped_files`. Use `hak_drops::point` for the temporary position keyed by `("moonglow.file-drop", ctx.viewport_id())`. Set it explicitly for each batch. Clear hovered_files after a drag. See the native checks in vendor/winit/MOONGLOW.md.

For the module, Import Files and Import Folder share the ERF plan (`Incoming`, `plan_import_of`, `import_incoming`). ResRef compares without regard to case. IndexMap keeps the module's spelling on replacement. File import refuses module.ifo, archives, .bak and .tlk. An archive can supply module.ifo. Both routes check GFF types. With automatic compilation enabled, an NSS without its NCS compiles in the staged module with its includers (`build::compile_named_with`). Large or slow batches use a job. Import stays one Undo step. The editor warns about unsaved script text because a dirty ScriptBuffer does not follow the module change.
