---
type: Decision
title: "Settings are shared live between Moonglow windows: watch, take what this window did not change, save within a second (review 5.16 SH1)"
description: "How two running Moonglow windows show each other's option changes at once, and the two traps (declined reload, write-back ping-pong) it guards against."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T15:09:55Z }
touches: ["apps/moonglow/src/main.rs:share_settings", "crates/mg-ui/src/settings.rs:taking", "crates/mg-ui/src/settings.rs:was_after_taking", "crates/mg-ui/src/lib.rs:take_settings"]
asks:
  - how does an option changed in one Moonglow window reach another
  - why does app.ron get saved within a second
  - what happens when another window changes the game folder
fingerprint: v2-160378ee08b1c014
created: 2026-12-05
author: augustaugur
---
Ruling Q11 = a. Each window runs a thread that stats `app.ron` once a second and wakes the window on change; the window then takes in, per setting, the file's value for every setting it has not changed since it last read/saved (`Settings::taking` = `saved_over` parsed back), and recomputes its "was" (`was_after_taking`) so taken values do not count as its own changes. A setting changed here is saved within `SAVE_SOON` (1 s), with `request_repaint_after` so the save happens even if nothing else redraws.

Game-moving settings (game/user folder, workshop, userpatch, aliases, edit language) go through `Action::ApplyOptions` like Options › OK (reload, unsaved-work question). `game_taken` remembers what was asked so a refused reload is not asked again at every save.

Checked: no setting that a frame writes from the window's own state bounces between windows (test `settings_taken_stay_while_the_window_draws`); if one ever does, keep it out of `taking`.
