---
type: Gotcha
title: Group exports replace only the names in the question
description: How folder conflicts are counted and which files Skip Those and Replace may write when another program is using the same folder.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T10:26:33Z }
touches: ["crates/mg-module/src/lib.rs:write_export_file", "crates/mg-module/src/hak_edit.rs:Extraction::write_files", "crates/mg-ui/src/widgets.rs:folder_conflicts"]
asks:
  - Why is an export reporting a file created while the question was open?
  - How does Skip Those avoid overwriting a new file?
  - Can hak extraction continue if a new file appeared?
fingerprint: v3-8541273a8688a6a9.06bd8a645b179a31.e5c0263463451ab2.f34b10490301d4f7
created: 2026-12-22
author: august
---
Snapshot the occupied names when planning the export. Replace approves those names only. Skip Those omits them even if the files disappear. Never check only at the prompt and then replace every output. The old conversation, area minimap, model and hak paths all overwrote an unlisted file created before the click. A tileset render also runs across frames, so keep its original choices.

Use mg_module::write_export_file in the chosen folder. For a new name it stages the bytes in the same directory and uses tempfile's persist_noclobber. An ordinary rename after an existence check would still replace a late file. A hak extraction logs the late files and continues. The resource browser also validates layer folders and staging names. Module tree Export as Files and To Scratch deliberately update writable files without a question. They replace an ordinary file without changing its other hard links and refuse symbolic links and read-only files.

The regressions extend the ordinary group export checks in mg-ui/tests/app/{tree,areas,blueprints,resources}.rs. Remove one output, open the question, create the missing file, then answer. Check the bytes of both listed and late files and an output after the collision. This is approval by destination name. It does not compare versions of an already listed file.
