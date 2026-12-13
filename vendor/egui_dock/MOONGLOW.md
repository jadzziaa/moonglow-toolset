# egui_dock, patched for Moonglow

egui_dock 0.22.0 as published on crates.io, with ten additions, in
`src/widgets/dock_area/mod.rs`, `src/widgets/dock_area/show/leaf.rs`,
`src/widgets/dock_area/show/window_surface.rs`, `src/widgets/dock_area/show/mod.rs`,
`src/widgets/dock_area/show/separator.rs`,
`src/dock_state/window_state.rs`, `src/dock_state/translations.rs` and
`src/widgets/tab_viewer.rs` (and `WindowBarButton` exported from
`src/widgets/mod.rs`), each marked "Moonglow's patch" there.

The first is `DockArea::main_surface_end_room(room)`. With it, the main surface's tab
bars have no leaf collapse arrow and no close-all-tabs button (the windows'
bars keep both, as `show_leaf_collapse_buttons` and
`show_leaf_close_all_buttons` say), and `room` points at the right end of
each main bar are left free of tabs, for the application's own buttons.
Without the call nothing changes.

Why: egui_dock decides those two buttons for the whole `DockArea`, every
tab bar or none. Moonglow's editor area is one `DockArea` whose main
surface holds the editor groups and whose windows are the floating
editors; the design draws the groups' tab bars with no arrow and no close
all (the tab menu's Close All does that) and a Split Editor button at their
right end, and the floating windows' bars with the arrow that folds the
window to its bar. The arrow cannot be drawn by the application instead:
folding a window goes through egui_dock's crate-private state. (The
reporters of GitHub issue 10 met the same limit: `docs/deferred.md`.)

The second is `TabViewer::on_tab_dragged(ctx, tab, layer, rect)`, called for
the tab being dragged once its title is drawn on its own layer and before
that layer is moved after the pointer (`Context::transform_layer_shapes`
moves only what is drawn on it by then): Moonglow paints the tab's kind
icon, modified dot and close button there, so that the tab dragged looks
as it did in its bar. Without an implementation nothing changes.

The third is `TabViewer::window_bar_button(ui, button, response)` (with the
enum `WindowBarButton`, `Collapse` or `CloseAll`, and whether the pane is
its window's only one), called for a window's collapse arrow and close
all once egui_dock has taken their clicks and before it paints them:
where it answers true, egui_dock paints nothing of the button (fill,
symbol, border) and gives it none of its tips, and the application
paints it and names it on the `Response` given. What a click does is
egui_dock's own, in each of its modes, the painted close all copying
egui_dock's logic: without the secondary button's modifier held, the
collapse folds the pane and the close all closes the pane's tabs
(through `TabViewer::on_close`, so a tab that asks asks), and its right
click menu offers to close the window; with the modifier held
(`DockArea::secondary_button_on_modifier`, Shift by default), egui_dock's
own close all only draws a "close window" symbol and a click on it does
nothing, and its collapse minimizes the window. Moonglow turns that mode
off (`secondary_button_on_modifier(false)`), so Shift changes nothing on
a window's buttons, and the names and tips it gives them are always
true. Without an implementation nothing changes.

Why: the Floating board draws a window's bar with the suite's icon
buttons (a chevron at the left, Close at the right beside Maximize, each
22 points square), and egui_dock's own are a triangle and a cross with no
accessible name; the collapse cannot be drawn by the application instead
(as above), and a screen reader found two unnamed buttons on every
window.

The fourth is `DockArea::window_end_room(room)` and
`DockArea::window_min_width(width)`: `room` points left free of tabs at
the right end of a window's tab bars, before its close all, as
`main_surface_end_room` leaves on the main surface's; and the least
width a window can be made, whether dragged or given a size
(`WindowState::set_size`, held to it). Without the calls nothing changes.

Why: Moonglow puts Maximize beside a window's close all; egui_dock laid
the tabs out to the close all, so in a narrow window the tabs ran under
Maximize and the last tab's close lay on the close all (one click there
closed the window), and a window narrower than its bar's buttons lost
Maximize altogether.

The fifth changes no API: in `show/leaf.rs` a window's collapse arrow is
made (`tab_collapse`) before the tabs rather than after them. Where it is
drawn and what it does are unchanged (its rect is the bar's left end);
only the order egui gives keyboard focus follows the order widgets are
made in, so Tab now reaches a floating window's bar left to right: the
arrow, the tabs, the close all. Made last, as egui_dock makes it, the
arrow came after the close all at the bar's other end. Moonglow's
Maximize, made by the application after the `DockArea`, is not in this
order: Tab goes from the close all to the window's body.

Why: the dialog pattern (U27) asks Tab to follow the reading order of
every bar; this is the smallest change that does it in a window's bar.

The sixth is `AccessibilityTranslations::separator` ("Resize" in
English), the name a separator between two nodes gives a screen reader
(`show/separator.rs`). Without it, the separator is a splitter with no
name.

Why: egui 0.37's test harness (egui_kittest) fails a test for every
input with no name, and a screen reader found a nameless splitter
between every two panes of the editor area.

The seventh is `WindowState::set_hidden(hidden)` and `hidden()`: a hidden
window is passed over where the `DockArea` shows its surfaces
(`show/mod.rs`), so neither it nor its tabs' contents are drawn and no
tab can be dropped on it, while its tabs stay in the dock state, where
the application finds them as before. Without the call nothing changes.

Why: Moonglow's Minimize takes a floating window off the screen into a
chip in its Status Bar (the owner's ruling of 2026-11-28,
`docs/minimize-windows-proposal.md`). Taking the window's surface out of
the dock state instead would lose its tabs to everything that looks for
a tab in the dock (opening a resource already open, the session, the
editors' own state).

The eighth is `DockArea::window_style(style)`: the `Style` the windows'
surfaces are drawn in (their tab bars, tabs, and buttons), where the main
surface keeps the `DockArea`'s own (`show/window_surface.rs` puts it in
place of the main style while a window is drawn, and back after). While
a tab is dragged over a window, the other windows are faded from this
style as egui_dock fades them from its own (`fade_dock_style`, the same
factor). Without the call nothing changes.

Why: a builder asked for windows' title bars to differ from their bodies
(the owner's ruling of 2026-12-05, "raised step"): Moonglow draws a
floating window's tab bar and the tabs behind in `title-bar`, a step
above the body, and the docked groups' bars in `bar`, which is hardly
one. egui_dock has one style for every surface of a `DockArea`, and the
editor area's groups and its floating windows are one `DockArea`.

The ninth is `TabViewer::context_menu_detaching(ui, tab, path, detachable)`,
called for a tab's context menu in place of `TabViewer::context_menu`
(`show/leaf.rs`): `detachable` is egui_dock's own condition for its
Eject row (the tab is in the main surface or not its window's lone tab,
and `allowed_in_windows`). Where it answers `Some(clicked)`, egui_dock
draws no Eject row of its own and moves the tab to a window where
`clicked` is true (and `detachable`), closing the menu, as its own row
does; where it answers `None` (the default, which calls `context_menu`),
egui_dock adds its Eject row after the menu as before. Without an
implementation nothing changes.

Why: Moonglow's context menus have their rows in one order of groups
(`docs/style-guide.md`, Context Menus), the tab's too: the row that
moves a tab to a window of its own, Moonglow's Move to New Window
(the owner's ruling CM-8), belongs with the window's Minimize and
Maximize, above the tab's plugins' commands and its Close rows, where
egui_dock's Eject came after all of them, with no separator.

The first six were ported from 0.21.1 to 0.22.0 (egui 0.37) as they were. Two things
moved with egui_dock's own changes: a window is made with the frame's
height too (`WindowState::create_window` takes `min_width` after it), and
egui_dock now names its close all and collapse buttons
(`Response::widget_info`, from `Translations::accessibility`) before
`TabViewer::window_bar_button` is called, so a name the application
gives there replaces egui_dock's; where it paints the close all, the
call comes after that name and before egui_dock's own paint, as for the
collapse.

The root `Cargo.toml` patches it in (`[patch.crates-io]`) and leaves it out
of the workspace. Drop it, and the patch, once egui_dock offers a per-surface
choice of those buttons, or Moonglow's editor area no longer needs one.
Moonglow Viewer takes `mg-uikit` by git tag, where this patch does not
apply: nothing in `mg-uikit` calls the additions. Everything else here is
egui_dock's own, under its MIT license (`LICENSE`).

The tenth is `WindowState::desktop`, a session-only viewport ID. The
host viewport draws the surface's existing tree directly in its client
area. Other viewports skip that surface. The native title bar handles
movement and resizing. Surface paths still identify the same tabs for
focus, close requests, and splits. This is independent of `hidden`,
which reserves a place for an in-app window on the status bar.
