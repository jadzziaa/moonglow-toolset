---
type: Decision
title: "Plugin API 0.14: ctx.project:set_claim, how a plugin writes the claims table"
description: "How set_claim gates, accumulates (one entry per cell, charged to the held budget), confirms and writes claims-table cells in the window and mg hosts, and why there is no manifest permission."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T08:34:11Z }
touches: ["crates/mg-plugin/src/runtime.rs:set_claim", "crates/mg-module/src/claims.rs:set_cell", "crates/mg-ui/src/plugins.rs:write_plugin_claims", apps/mg/src/plugins.rs]
asks:
  - how does a plugin write to the claims table
  - why is set_claim not allowed in a check or event
  - "when are a plugin command's claim writes written to disk"
  - is there a manifest permission for writing claims
  - "is set_claim held to the job's memory budget"
fingerprint: v2-e126794724e8d62c
created: 2026-12-04
author: augustaugur
---
- Gate: `Shared::may_claim`, set only by `run_command`. Checks, events, panels, layers and the console get a Lua error that names the rule ("only a command may call it"). So `mg verify` cannot write.
- Permission: Moonglow has no manifest permissions. Write permissions are `Host::ask(Question::Confirm)`, once per job (as hak writes). The first `set_claim` that can set its cell asks (a refusal, such as conflict markers, comes before the question); the text names the table, not the cell, since the yes covers the whole job. A no is a job error. The orchestrator's brief asked for "its own permission"; this follows the hak pattern (reported as a deviation).
- Accumulate: the job keeps the decoded text (`claims_text`), runs `mg_module::claims::set_cell` on it per call, and re-parses into `ws.module.project_file.claim_table` so `claim()`/`claims()` read it back. `Outcome::claims` holds one `ClaimWrite` per cell (area, column with case aside), its last value, in the order first set (review 5.16 RP1: each call used to push one, unbounded and uncharged, so a loop of large values passed the 512 MB held budget). Each new or grown entry is charged to `budget_held` as 64 + column + 3 × value bytes (the value is also in `claims_text` and the re-parsed `claim_table`); a shrunk one gives the difference back. The charge comes before anything changes, so a refused call leaves the job's table as it was. Refusals (no table, conflict, no row, unknown column, Area column, control chars) are `nil, "<file>: <why>"`, not errors.
- Write: hosts call `ClaimWrite::write(claims_path)` -> `claims::write_cell` (keeps encoding/CRLF, rewrites only the row via `Table::with_row`). Window: after edits go in (`Ok(true)`, or no edits); on the Protected Area hold the claims ride in `PendingPluginApply::claims`, written in `finish_plugin_apply`, dropped on cancel. Then `claims::reread`. Not undoable (as Claim This Area). mg: after `edits::run` succeeds, `--dry-run` notes only, `--yes` needed for the confirm.
- Gotcha: `manifest::tests::a_command_is_put_in_a_submenu` uses the next API (now "0.15") as the unknown version; bump it with each API.
