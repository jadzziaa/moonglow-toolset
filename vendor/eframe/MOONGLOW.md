# eframe, patched for Moonglow

This is eframe 0.37.0 as published on crates.io. The changes of December
19, 2026 are in src/native/run.rs, wgpu_integration.rs and
winit_integration.rs. The licenses come from the same revision of egui,
3c6eb8261c3293ad9c7ea1ed58487e038860ebef.

A detached editor is an immediate viewport. It needs the main window to
run the UI. On Wayland the compositor can withhold the main window's
frame callbacks while another window is visible. When the main window
misses a redraw, let a visible child's redraw drive the parent pass.
Update shared textures and answer clipboard requests, but do not acquire
or present the starved surface. Its own redraw resumes ordinary painting.
With every window hidden the app can still run logic.

On X11, after minimizing every window, the cached information about the
children can say they are all minimized indefinitely. Recheck them when
deciding whether the parent can skip the UI. Skip this query on macOS
because it can deadlock there. These changes apply to wgpu.

To check an upgrade, run the desktop_windows harness on Wayland and
XWayland with one and two editors. Minimize the main window, type and
paste in the editor, minimize every window and restore just one editor.
Check that the editor updates immediately, the main window receives no
stray paste, and all windows resume painting when restored. Close the
minimized main window with unsaved changes and check for the prompt.
Repeat on Windows and macOS where available.

Drop the patch, the workspace exclusion and this copy once upstream
handles both cases. Check the tests above and the clipboard delivery
timing in mg-ui. Regenerate Cargo.lock and the Flatpak source list.
