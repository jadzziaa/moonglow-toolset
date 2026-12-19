---
type: Gotcha
title: Paste and text menu keys in desktop windows
description: "Why a desktop window needs the main window to read the clipboard, how to route its answer, and which viewport owns a menu key before the pass begins."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T02:55:59Z }
touches: ["crates/mg-ui/src/widgets.rs:request_paste", "crates/mg-ui/src/widgets.rs:text_menu_input", "crates/mg-ui/src/desktop.rs:desktop_ui", crates/mg-ui/tests/app/desktop.rs]
asks:
  - Why does Shift+Insert fail only in a detached editor?
  - Why does Enter leave a desktop text field menu open?
  - When does eframe answer RequestPaste if the main window is minimized?
  - How can a lost Paste Set request steal the next Ctrl+V?
fingerprint: v3-fd9b25ed11795d18.61febc2db64c9bf9.707301590a7110cd.d97686647aa675de.693c3ab351547388/6615deee9bcc9cc2/cf092b6618d0e159
created: 2026-12-19
author: august
---
In eframe 0.37 with wgpu, run_ui_and_paint drains actions_requested after painting. render_immediate_viewport never drains it. A RequestPaste sent directly to an immediate viewport will wait forever. Ctrl+V still works because it arrives as an event. Reproduced on Linux XWayland in a detached script and checked against the same script in the main window.

Use widgets::request_paste. For a desktop window it asks the root for RequestPaintWhileHidden plus RequestPaste. The outer pass queues the command after painting frame N. The backend reads the clipboard after painting N+1 and puts the reply first in the input for N+2. Recheck that order on eframe upgrades. A broad search for a later paste would intercept the main window's own Ctrl+V after an empty clipboard. Route each reply once and discard it if the requesting window closed, lost focus or was blocked. Clear its PasteAsked on focus loss as well.

The text menu's input_hook runs before egui switches the active viewport for begin_pass. Look up and write back TextMenus using input.viewport_id. Using ctx.viewport_id() here reads the parent while the child has the keys. Shift+F10 opened the child's menu but Enter never reached its Paste command.

The desktop tests model eframe's command order. Also check a real native window after a backend change, with the main window visible and minimized. Copy with Ctrl+Insert, paste with Shift+Insert, cut with Shift+Delete, paste again, then compare Ctrl+V. Check the text menu in a second field too.
