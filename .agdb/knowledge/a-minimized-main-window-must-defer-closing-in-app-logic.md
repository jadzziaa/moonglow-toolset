---
type: Gotcha
title: "A minimized main window must defer closing in App::logic"
description: "A hidden eframe window can process Close without calling App::ui, bypassing the save question."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T07:06:14Z }
touches: ["apps/moonglow/src/main.rs:close_request"]
asks:
  - Why can closing a minimized editor lose unsaved work?
  - Where must Moonglow cancel a close request?
  - How do we reproduce a logic-only close?
fingerprint: v2-a1f4463888bd1657
created: 2026-12-19
author: august
---
eframe 0.37 can decide to quit in a logic-only tick, whether winit reports a minimized window (X11) or misses a Wayland frame callback. App::ui alone is too late. Send CancelClose on every request until quit_requested, queue one Action::CloseWindow, and ask to restore and focus the window so the ordinary save question can be answered. Logic runs before ui even on visible frames. Running the check twice can queue the question twice.

On December 19 the old Linux application, launched in a private KWin session with an unsaved script edit and closed by the compositor while minimized, exited cleanly on both XWayland and Wayland without asking. This is not a panic and recovery-on-unwind cannot help. The same fixture after the fix stayed open with the question and the edit in memory on both. The visible XWayland control also asked. The run used no real module or user folder. See a_hidden_window_defers_close_until_the_app_can_ask_once, and repeat with a real compositor after backend updates.
