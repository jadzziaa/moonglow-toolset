---
type: Decision
title: "Hak source write-back (issue 60): [haks] link, Saving::changes base, pending retry"
description: "How the hak editor's Save updates a linked nasher source: the [haks] link, the minimal base read before the write, the pending retry, and the default target by packed file name."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T01:17:01Z }
touches: [crates/mg-module/src/hak_source.rs, "crates/mg-module/src/hak_edit.rs:Saving::changes", "crates/mg-ui/src/hak_view.rs:source_done", "crates/mg-module/src/nasher/project.rs:Project::open_packing", "apps/mg/src/main.rs:hak_source"]
asks:
  - how does saving a hak update its nasher source
  - where is the link from a hak to its source folder kept
  - what base does the hak source update use
  - what happens when the hak source update fails
fingerprint: v2-2c596cb9c3e22d1d
created: 2026-12-04
author: augustaugur
---
- Owner ruling (2026-12-03): "hak source: as recommended" (issue 60 triage A1, B1, C1, D, E1). Opening a hak from its source was left out (deferred.md, nasher projects).
- Link: `[haks]` in the team's moonglow.toml, `name = "path"` or `{ path, target }`, team-only, skipped beside a .mod. `ProjectFile::hak_source(file name)` resolves it; `set_hak_source` writes it via `with_value_in` (keys lowercased). The hak editor uses the link only when the module whose project file has it is open (`app.ws`).
- Base without reading the whole hak: `Saving::changes()` (call BEFORE `write`) = items whose `Source` is not `Archive` (saved) + the old archive's bytes for keys no longer Archive-sourced (base). Unchanged keys are in neither, so `Project::unpack(current, saved, Some(base))` leaves their source files alone. Project::open still reads every source file (accepted cost).
- Failure: hak stays saved; `HakDoc::source_pending` keeps the changes; Update Source retries; the next save merges with `Changes::then` (base = state before the first save; a key new in the first and removed later is a harmless removal).
- Default target: `Project::open_packing` takes the target whose `file` name equals the packed file's (`Package::target_packing`), else the module target for .mod/.nwm, else an error. `mg update-project HAK` with no DIR walks up from cwd to the first moonglow.toml and follows its link.
- Not tried: Windows replacing the open hak (deferred, waits on a Windows machine).
