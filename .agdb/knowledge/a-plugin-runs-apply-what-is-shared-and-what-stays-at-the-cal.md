---
type: Fact
title: "A plugin run's apply: what is shared and what stays at the call sites"
description: "Why plugin_edits_went_in and plugin_edits_kept_out leave the error line, stale_panels and keep_plugin_settings to their callers, and why run_plugin's finish closure keeps its tail (Review 5.16 ED1)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T12:00:11Z }
touches: [crates/mg-ui/src/plugins.rs]
asks:
  - Why does finish_plugin_apply call stale_panels itself when plugin_finished does not?
  - "Can run_plugin's finish closure drop its stale_panels and keep_plugin_settings tail?"
  - Why does cancel_pending_plugin_apply say no error line?
  - "Where are a plugin run's success and rollback steps written?"
fingerprint: v2-670665e64ed8b19b
created: 2026-12-05
author: augustaugur
---
* plugin_edits_went_in (claims, haks onto hak_steps against last_step, "changed N resources") and plugin_edits_kept_out (take_haks_back, reload_resources(false) where a hak changed, "what it set is not kept") are shared by plugin_finished, finish_plugin_apply and cancel_pending_plugin_apply.
* run_plugin's finish closure runs stale_panels and keep_plugin_settings after EVERY run that is not held (no edits, a failed job, canceled, an apply error), not only after edits went in. So it cannot be moved into the success function, as review ED1 proposed. finish_plugin_apply runs them itself only on success.
* A difference that stays: a direct run whose apply fails still has its panels staled by the closure; a held run that fails after the Protected Area window, or is canceled, does not.
* The error line stays at the call sites: Cancel has none.
* reload_resources reaches load_order_changed, which calls cancel_pending_plugin_apply. pending_apply is already taken at both callers, so this is harmless.
