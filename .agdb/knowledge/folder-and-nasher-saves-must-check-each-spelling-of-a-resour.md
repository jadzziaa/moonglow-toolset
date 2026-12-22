---
type: Gotcha
title: Folder and Nasher saves must check each spelling of a resource
description: "How saving an unrelated edit could discard an outside change when two filenames differed only in case, and which bytes to compare before consolidation."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T05:31:26Z }
touches: ["crates/mg-module/src/lib.rs:Module::write_folder", "crates/mg-module/src/nasher/project.rs:Project::save", crates/mg-module/src/folder.rs]
asks:
  - Why did a save remove my new uppercase copy of a resource?
  - Which file wins when a Nasher source exists with two spellings?
  - Why retain the bytes of the spelling not selected at open?
fingerprint: v3-2862935aeccc1cad.e4ac99d9f26bea60/8a58f5a71e0946a8/34e7385a3d87e7e8.89c990a03e30d1f9.70a099d7059a38eb
created: 2026-12-22
author: August
---
ResKey ignores ASCII case. On a case-sensitive disk, its second spelling can be an independent file. An open folder uses the newest spelling. Nasher uses the mixed-case source that its pack would rename onto the lowercase file. Both save paths can therefore replace or remove a file even when the builder never touched the resource.

Comparing only the selected source missed a file added later and an edit to the older spelling. Nasher also skipped the selected source when the resource was unchanged. Both cases reproduced on unrelated saves. Keep the other file's original bytes for preflight and check the names being consolidated before applying any writes. Leave the selection and warning rules intact. The two checks_every_spelling_before_writing tests assert that even an unrelated new script was left unwritten on conflict.
