---
type: Gotcha
title: "A hold quiet inside a share took nothing: quiet-alone in MOONGLOW_LOCKS_HELD"
description: "Why MOONGLOW_LOCKS_HELD says quiet-alone for an exclusive holder, and why hold quiet inside a share or a hold display is refused."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T12:30:20Z }
touches: [tools/locks.sh, crates/mg-testkit-gpu/src/quiet.rs]
asks:
  - why does hold quiet refuse under hold display
  - what is quiet-alone in MOONGLOW_LOCKS_HELD
  - did a timing run time a shared machine
  - what must an outside program export when it holds the quiet lock alone
fingerprint: v2-854692485beefc35
created: 2026-11-30
author: augustaugur
---
A hold inside a share (hold display shares quiet) saw quiet in MOONGLOW_LOCKS_HELD, took nothing and timed a shared machine unannounced (2026-11-30). An exclusive holder now exports quiet-alone beside quiet; hold quiet under quiet without it refuses (status 2; panic, quiet::NOT_ALONE). Plain quiet from an older exclusive holder is refused too, on purpose. held_list() in quiet.rs builds what a Rust holder tells its children (display::held_by_us uses it). client_nui.rs and joined.rs set the variable to 'display' alone (they drop quiet): nothing there nests a hold quiet.
