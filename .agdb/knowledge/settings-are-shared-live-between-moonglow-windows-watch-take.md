---
type: Decision
title: "Options are shared live between Moonglow windows: watch, take the options this window did not change, save within a second (review 5.16 SH1)"
description: "How two running Moonglow windows show each other's option changes at once, why layout is not shared, and the declined-reload trap it guards against."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T15:36:54Z }
touches: ["apps/moonglow/src/main.rs:share_settings", "crates/mg-ui/src/settings.rs:taking", "crates/mg-ui/src/settings.rs:was_after_taking", "crates/mg-ui/src/lib.rs:take_settings"]
asks:
  - how does an option changed in one Moonglow window reach another
  - why does app.ron get saved within a second
  - what happens when another window changes the game folder
  - why does hiding a panel in one window not hide it in the other
fingerprint: v2-92d639dafbaee9dc
created: 2026-12-05
author: augustaugur
---
Ruling Q11 = a. Each window runs a thread that stats `app.ron` once a second and wakes the window on change. The window merges the file over what it last read/saved (`saved_over`) and then takes only the Options fields from that (`Settings::taking` builds an `OptionsDraft` from the merge with `opened` = this window's settings and calls `apply`, the same path as Options › OK). Layout state (dock/panel/window sizes, panels shown, open editors' state, recent modules, this run's own) is not taken: a first version took every persisted field, which mirrored hiding the Log or dragging a dock into the other window; the advisor flagged that the ruling says "option".

`was_after_taking` recomputes the window's baseline so taken values are not its own changes; untaken fields keep their old baseline, so the next save leaves the other window's layout in the file. A change here is saved within `SAVE_SOON` (1 s), with `request_repaint_after` so the save happens even if nothing else redraws.

Game-moving options (game/user folder, workshop, userpatch, aliases, edit language) go through `Action::ApplyOptions` (reload, unsaved-work question); `game_taken` remembers what was asked so a refused reload is not asked again at every save.
