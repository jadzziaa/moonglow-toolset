---
type: Decision
title: "nasher left-out files: what another target packs is not listed, except a module's own kinds"
description: "Which source files Moonglow calls left out of nasher.cfg's include, and what Add Left-Out Files may take in."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T12:18:48Z }
touches: ["crates/mg-module/src/nasher/project.rs:left_out_of", crates/mg-ui/src/problems.rs]
asks:
  - "Why are a hak's files not listed as left out of the nasher include?"
  - Which file types are still reported when only another nasher target packs them?
  - Why does Add Left-Out Files add an include line per folder sometimes?
  - Where are the left-out nasher files listed?
fingerprint: v2-ddd597adcb062c27
created: 2026-12-12
author: August
---
Ruled by the owner (12 December 2026, a builder keeping hak files beside module scripts).

- A file another target of nasher.cfg covers (and does not filter) is not left out.
- Exception, for a module target: jui, txt (beside its jui), nss, ncs, GFF-as-JSON kinds, and 2da only where the module target packs a 2DA. These are listed apart ("packed by target X"), so a NUI window moved out of the include (574b09d9a) is still said. 2da is conditional so a builder's hak 2DAs stay quiet.
- The Log counts by type, names no path; paths are Problems' Source::Nasher, synced from Project::left_out_rev (not from warnings, the lists also change silently on save and reload).
- take_in_left_out never makes the edited target cover a file another target covers: whole-base line, else per folder, else per file.
