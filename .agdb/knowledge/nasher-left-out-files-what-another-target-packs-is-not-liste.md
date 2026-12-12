---
type: Decision
title: "nasher left-out files: what another target packs is not listed, except a module's own kinds"
description: "Which source files Moonglow calls left out of nasher.cfg's include, and what Add Left-Out Files may take in."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T16:13:31Z }
touches: ["crates/mg-module/src/nasher/project.rs:left_out_of", crates/mg-ui/src/problems.rs]
asks:
  - "Why are a hak's files not listed as left out of the nasher include?"
  - Which file types are still reported when only another nasher target packs them?
  - Why does Add Left-Out Files add an include line per folder sometimes?
  - Where are the left-out nasher files listed?
fingerprint: v2-e8c8439f42a8b105
created: 2026-12-12
author: August
---
Ruled by the owner (12 December 2026, a builder keeping hak files beside module scripts).

- A file another target of nasher.cfg covers is not left out. Include and exclude only decide that: a target's filters play no part.
- Exception, for a module target: jui, txt (beside its jui), nss, ncs, GFF-as-JSON kinds, and 2da only where the module target packs a 2DA. These are listed apart ("packed by target X"), so a NUI window moved out of the include (574b09d9a) is still said. 2da is conditional so a builder's hak 2DAs stay quiet.
- The Log counts by type, names no path; paths are Problems' Source::Nasher, synced from Project::left_out_rev (not from warnings, the lists also change silently on save and reload).
- Every include line Moonglow adds or suggests (Add Left-Out Files, Verify's nui-sources, mg nui, the NUI Creator, the save warning) comes from Project::include_lines: a whole-base line, else per folder, else per file, taking in no other target's file.
- A NUI window only another target packs is named with that target and gets no line.
