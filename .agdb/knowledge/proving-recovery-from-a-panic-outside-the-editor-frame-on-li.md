---
type: How-to
title: Proving recovery from a panic outside the editor frame on Linux
description: "A controlled Wayland and XWayland run distinguishes frame, worker and event-loop recovery."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T08:20:35Z }
touches: [apps/moonglow/src/main.rs, "crates/mg-ui/src/recovery.rs:Moonglow::recovering"]
asks:
  - Will recovery run if end_pass panics instead of the editor?
  - Which panic paths write the recovery copy before App drops?
  - How can I verify the crash copy without touching a real module?
fingerprint: v3-d3e032321ce61da4.199bf5a668c0d19c/b399325b2ffe065f/9537ab36cbec71d3.66bdc7047ddc1d30
created: 2026-12-19
author: august
---
Use a private virtual KWin display and isolated HOME and XDG directories. Build scratch copies of main with ordinary update/network checks off, dialogs suppressed and the real recovery hooks intact. Give each a fresh module. Apply a distinct unsaved NSS edit through the workspace. Record the number of recovery copies immediately before and after App::drop. Check the edited script inside the recovered ERF and compare the original module byte for byte. A lock file left on disk does not mean a process holds it.

On December 19, 2026, Wayland and XWayland agreed. A panic inside recovering and a worker panic with a later frame each left one copy before drop. A panic immediately outside recovering and one in the egui end-pass callback each went from zero to one during drop. An idle panic wrote a report without a copy. A clean exit with no changes wrote neither. This tests unwinding. A hard abort or signal can bypass drop.

A panic in the recovery writer itself counts as a failed write. The next autosave interval retries it even when there are no more edits. Reporting this panic to the worker hook would start another failing writer every frame. Check `a_failed_autosave_is_told_and_tried_again`.
