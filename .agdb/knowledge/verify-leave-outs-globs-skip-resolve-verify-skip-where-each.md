---
type: Decision
title: "Verify leave-outs: globs, Skip::resolve, [verify] skip, where each word came from"
description: "GitHub issue 62: Verify's Also leave out, mg verify --skip and moonglow.toml's [verify] skip take globs by project_file::Patterns (the [used] rule); Skip::resolve matches them once a run against the custom layers and records matches; words carry their source (Given); unmatched words warn, not refuse; JSON skipped became objects. GitHub issue 66: hak words (hak:cep2*, cep2*.hak) take the same globs; a refused [verify] skip word is said again by Verify."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T04:52:02Z }
asks:
  - "Can a hak word in Verify's leave-outs be a glob (hak:cep2*), and where is it resolved?"
  - "Why did mg verify --skip 'ashto_*.mdl' do nothing, and where are glob words handled now?"
  - "When does a Verify leave-out glob take effect, and why does Skip::resource return false for a glob before resolve?"
  - "Is a Verify word that matches nothing a warning or an error, and why?"
  - "What shape does mg verify --json give for skipped, and what does from mean?"
created: 2026-12-06
author: augustaugur
---
## Decided
- One glob rule: `project_file::Patterns` (nasher's `glob::to_regex`, case-insensitive, anchored; regex_lite). Verify's leave-outs use it too; globset was not added. `Patterns` has a combined regex (`any`) tried first; `Patterns::hits` gives each glob a name matches.
- The bug: `ResKey::from_filename` accepts `*`, `[` as letters, so a glob was taken as an exact name. `Skip::add_word` checks `nasher::glob::has_magic` FIRST and sends it to `add_glob`. A glob in a resource word (`name.ext`, extension a known type unless it has glob syntax or `{`) or, since GitHub issue 66, a hak word (`hak:cep2*`, `cep2*.hak`); in a group, check, `references:`: refused.
- Globs are kept as strings in `Skip` (so `const NONE` and `Eq` stay) and resolved by `Skip::resolve(&ResMan)` / `resolve_in(keys, labels)`: each custom-layer key once (`doctor::custom_keys`, all types), hits put into `resources`, so every existing `skip.resource()` check works. Before resolve a glob leaves nothing out: callers (mg verify, the window's Verify job) must resolve after the resman is built. mg-plugin's testing uses `Skip::parse` without resolve (no globs there).
- `Given` (Project, Options, Command): `parse` = --skip, `read` = Options, `extend(words, given)` for the project's `[verify] skip`. A repeated word merges sources.
- A word that leaves nothing out (resource word with no match, `hak:` naming no custom layer) is a WARNING (team lists span modules); wrong-kind words stay refused.
- `Skip::split` keeps `{a,b}` one word; clap's `value_delimiter` was dropped from `--skip`, the value split in the command.
- JSON `skipped`: `{word: {"from": [...], "matched": [...]?}}` (was `null`).
- Hak globs (issue 66): kept in `Skip::hak_globs`; `resolve_in` matches them on the custom layers' names (label without `hak:`), puts the matched labels into `sources` (so every `skip.source()` check works) and `matched_haks` (JSON `matched` as `hak:NAME`; "(2 haks, ...)"). Stock haks of the game are not custom layers, so never matched. `hak:NAME.hak` still means a hak named `NAME.hak`.
- A refused word of `[verify] skip` is a project-file warning AND, in `ProjectFile::verify_refused`, said again by Verify itself (mg: `warning: ...` replacing the raw note; window: `Verify: ...` in the log), so nobody thinks it was left out. Project-file warnings in general unchanged.
## Watch out
- `[verify]` is team-only (user.toml warns). Moonglow 5.18.0 warns "[verify] is not a section Moonglow reads" and reads the rest.
- Options' `VerifyFound` compares equal always (not a setting); it caches lines by field text.
