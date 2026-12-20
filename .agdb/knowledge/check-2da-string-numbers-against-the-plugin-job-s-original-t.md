---
type: Gotcha
title: Check 2DA string numbers against the plugin job’s original tables
description: "Why an opt-in string check keeps the IFO the job opened, even if a plugin writes a different one."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T06:14:47Z }
touches: ["crates/mg-plugin/src/tables.rs:twoda_api", "crates/mg-module/src/table_desc.rs:Kind::name_fix"]
asks:
  - How do plugins check talk-table references in a 2DA?
  - Why does replacing module.ifo inside a plugin change which string faults are reported?
  - Why should a missing custom talk table sometimes go uncounted?
fingerprint: v3-4a0d1a1f2ed06898.361003cf252b3b04.4bfd0c94344c7424
created: 2026-12-19
author: august
---
Use d:faults(table, nil, true) for API 0.16 string checks. Field edits can stay in the workspace, but writing the whole module.ifo replaces its resource immediately. In a console regression, removing Mod_CustomTlk one way preserved the original counts, the other way made valid custom lines look missing. Game data stays fixed for the job. Keep the matching IFO as shared bytes and compute the counts only when asked.

An absent custom name makes a custom string number invalid. An unreadable IFO or an unavailable named table leaves the count unknown. Use TalkTables::UNCOUNTED, including when checks are off, so malformed numbers still get diagnosed without matching English error text.

The Cell panel can correct a name for a known value in a closed list or a combination of named flags. It cannot infer the intended string, row or number. Never offer a correction for an old cell while a new value is being typed.
