---
type: Gotcha
title: Tooltip text can come from outside the UI
description: "Where to check the shared Verify, NUI, wizard, and tile hints, including disabled actions and remapped shortcuts."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T14:19:11Z }
touches: [crates/mg-module/src/doctor.rs, "crates/mg-ui/src/options.rs:verify", "crates/mg-ui/src/area_view/header.rs:tiles_items", "crates/mg-ui/src/nui_view/events.rs:explanation"]
asks:
  - How do I audit the tooltips that are missing from a search for on_hover_text?
fingerprint: v3-d17fb87d421b0847.63bbce7fd3ccba6e/170a426536f7f780/91732d6bf0dcc37d.f469b7554ae68577.207c2aa78d079eab.bac7e823dd5e6ab6
created: 2026-12-22
author: august
---
Options under Verify shows each built-in check’s description from `Check::about`, also the text in `mg checks` and the `about` property of `mg --json checks`. A scan confined to the UI missed 61 strings. Compare the visible tip with the corresponding check and compare the CLI IDs, groups, and order with the previous version. The descriptions can change without changing those identifiers or the findings.

Follow helpers and their callers. The NUI event picker and Add Handler share `explanation`. The same words once described Focus gained and Focus lost. The ResRef fields share `made_from_the_name`. The Problems heading uses `again`. A disabled tile command needs the reason before the shortcut, whether the command is on the row or in Tiles. Check with an empty selection, a mismatched clipboard, and rebound and unbound keys. Project help, plugin help, diagnostic detail, and paths can contain arbitrary text.
