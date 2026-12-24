# winit, patched for Moonglow

winit 0.30.13 as published on crates.io, with two changes under the
original Apache-2.0 license (`LICENSE`). The root `Cargo.toml` selects
this copy with `[patch.crates-io]` and excludes it from the workspace.

## Nested macOS events

In `src/platform_impl/macos/event_handler.rs`, an event that comes while the
event handler is already running is kept and handled after it returns,
where winit panicked ("tried to handle event while another event is
currently being handled") in a callback that cannot unwind, and the app
aborted. That is rust-windowing/winit#3992, open when this was written
(2026-11-08). A native file dialog (`rfd`'s `runModal`) runs a nested run
loop inside Moonglow's frame, and resizing the dialog, or dragging a file
from Finder over the window, brought such an event: a builder's report on
macOS, the Open dialog resized.

Drop this part when eframe uses a winit release with the fix for #3992
or when Moonglow's file dialogs no longer block the frame.

## Native file drags

`Window::file_drag_position` reads a hover or consumes the release point
for one batch, in client pixels. The drag source can grab the mouse.
Ordinary cursor events then stop, sometimes after a cursor leave. The
window keeps the release point separate from later hover events. If the
file count differs or two drops reach one UI pass, report no position.

* On X11 use the last `XdndPosition` for this source and target. Translate
  root coordinates to client pixels. Request the URI list once. If the
  button comes up first, finish the drop when the selection arrives.
  A position can reach the X queue while the event loop waits on the
  socket. Allow one more queue check 75 ms after a drag message. Earlier
  window events still run immediately. Leaving or finishing clears the check.
  Two drags can have the same timestamp. Keep a separate reply property
  per outstanding [selection request](https://xorg.freedesktop.org/archive/current/doc/xorg-docs/icccm/icccm.html)
  until its reply arrives. Reuse these properties. If 32 requests still
  await replies in one window, refuse the next one. See the
  [X11 drag protocol](https://www.freedesktop.org/specifications/xdnd/).
* On Windows the OLE callbacks receive `POINTL` by value. Convert the
  screen point to client coordinates, including in `Drop`.
* On macOS convert `draggingLocation` through the flipped content view
  and use the window's scale factor. Read the point again on release.

The event API still supplies one path per file. Keep this part with
the [eframe patch](../eframe/MOONGLOW.md) until the upstream libraries
provide native file drag positions. Check a slow drag, a quick release
before the selection reply, a canceled drag followed by a new one,
a pair of files and two separate drops before the next UI update.

In the vendored crate, `cargo test --lib` checks the batch state and
matching replies for canceled drags with identical timestamps. On X11,
stop periodic redraws and send the first position about 25 ms after
`XdndEnter`. Wait for the selection request without sending more input.
Also send two positions and a drop for a plain text drag.
Check both rejected statuses and the rejected finish,
then drop a file. A reply for a canceled drag must not change the new one.
