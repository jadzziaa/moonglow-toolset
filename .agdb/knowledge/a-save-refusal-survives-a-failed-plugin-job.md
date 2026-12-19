---
type: Gotcha
title: A save refusal survives a failed plugin job
description: "How to preserve each refusal when a later resource times out, a program crashes or an event ends early."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T12:32:23Z }
touches: ["crates/mg-plugin/src/runtime.rs:run_event", "crates/mg-ui/src/plugin_events.rs:hold_save", "apps/mg/src/plugins.rs:SaveGuard"]
asks:
  - "Why can't a failed save guard discard its output?"
  - Why does a resource event use one process per batch?
  - How can a program check every changed resource before saving?
  - What do we keep after a plugin job fails?
fingerprint: v3-f8d0f9c897d23c54.7317734f31f24e45.dfd6aa58bf13fd13.64134168476fc44d
created: 2026-12-19
author: august
---
The refusal belongs to the resource the handler was checking. Keep its key and reason even when a later call in the batch fails. Return the refusals on the error path in both runtimes. The window, the command line and a direct event run must report them. Never retain proposed edits or fixes on that path. A failure without a refusal remains a warning.

Starting a fresh interpreter per changed resource used up the shared event budget before the checks finished. A program now gets one run per matching batch. Its first event is in the job and ctx.event:next advances through the others. Require all matching resources to be consumed unless the handler refused. An ordinary successful exit after checking just one of several is an incomplete check. The last event stays current for final messages.

On Unix, waitid with NOWAIT lets the host check for exit before it reaps the process. Keep that PID reserved through process group cleanup. A caller that kills the host without running its cleanup can still leave programs behind. The CLI handles interrupts during staging and execution.
