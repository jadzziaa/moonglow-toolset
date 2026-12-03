---
type: Decision
title: "Plugin API 0.13: ctx.project claims, ctx.module:haks, ctx.ui:status, [commands] on_open; covers deferred"
description: "How API 0.13's pieces get their data (claims from the job's project_file, haks from a host-made HakPlace snapshot, status through Host::status into a shared map), how on_open is ordered and trusted, and why covers was deferred."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-03T12:10:57Z }
touches: ["crates/mg-plugin/src/runtime.rs:project_api", "crates/mg-plugin/src/runtime.rs:haks_api", "crates/mg-module/src/game_data.rs:hak_places", "crates/mg-ui/src/project_commands.rs:on_open_frame", "crates/mg-ui/src/plugins.rs:Statuses", "crates/mg-module/src/claims.rs:Claims"]
asks:
  - "where does ctx.module:haks get where each hak is found"
  - why is from user workshop game nwsync and not folder or development
  - "when does [commands] on_open run and how is it trusted"
  - why was the covers hak finding field not built
fingerprint: v2-2d72ba0a53395298
created: 2026-12-03
author: augustaugur
---
- **Claims** (`ctx.project:claims()/claim()`): read from the job's own `ws.module.project_file` (`claims.file` + `claim_table`), so every host (window, `mg plugin run`, `mg verify`, plugin tests) has it with no wiring. `Claims` now keeps `columns` and each `Claim.cells` (all columns; `Table::read` already split them, `parse` used to drop them). `holder` is the bare `Claim.builder` code, NOT `Claim::holder()` (that is "ab since DATE"). Moonglow's `merged`/`holder` override a column of the same name. Unreadable table: `claim_table` is None -> nil.
- **Haks** (`ctx.module:haks()`): NOT derived from resman `hak:<name>` layers (add_haks stops at the first unreadable hak, so later haks have no layer). The host makes `Input::haks` with `Module::hak_places(install, nwsync_state)`: `GameInstall::find_hak` order (user hak/, Workshop items, data/hk), then `State.haks` (NWSync, on disk nowhere). `from` words = `HakFrom::word`: user/workshop/game/nwsync. There is no "development" hak place (development/ is a resource folder, `Local::of_priority` ignores it too). Window: `plugin_haks()` beside `plugin_nwsync()` at the 4 Input sites + `jobs::Context.haks`; mg: `haks_for()` beside each `game_for()`. None without an install -> nil. The window keeps the places 2 s (`Moonglow::hak_places`, `HAK_PLACES_KEPT`, keyed by the hak list and NWSync haks): panels, layers and at-once events would otherwise stat the hak folders on every run. Plugin tests (`testing.rs`) give no places: nil there.
- **Status**: `Host::status(id, name, text)`, default logs `status: TEXT` (mg). Window: `plugins::Statuses` (Arc<Mutex<BTreeMap id->(name,line)>>) in `Plugins.statuses`, cloned into `jobs::Context.statuses` and the at-once `AtOnce` host, so a long job's line shows live; `update_shown` appends them as Status Bar counts (they drop first when narrow); a count shows whole or not at all, so a line is cut to `PLUGIN_STATUS_SHOWN` (60) characters with an ellipsis, whole in its tip (picture: screens.rs `plugin_status_line`). Cleared in `close_keeping`; `plugins_changed` keeps only enabled ids. Panels/layers' hosts ignore it.
- **on_open**: `[commands] on_open` is intercepted before `command()` (it is a valid command name, and would otherwise be a command whose shell text is its value). Set in `open_module` only (not recovery or new), cleared in `close_keeping`. `on_open_frame` runs after `next_plugin_event` and waits for: no job, no queued event, no project-plugin question, no held protected run, no pending ask -> after module-opened jobs. Allowed -> pushes `Action::ProjectCommand` (the save question if module-opened edited); else `Ask{on_open:true}`. Refusal not stored: next open asks again. Trust: on_open needs its own allowance too (`on_open:NAME` in `allowed_commands`, beside NAME), so a command allowed from the menu is asked about again once a checkout adds on_open (the owner's orchestrator, 2026-12-03: the menu's trust was given for a run the builder starts). Allowing an on_open ask stores both.
- **covers** deferred (docs/deferred.md, Automation): a missing hak's contents are unknown, so Verify cannot attribute missing resources to it; counting all of them would hide real broken refs.
