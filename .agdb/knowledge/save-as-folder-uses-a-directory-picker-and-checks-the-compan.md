---
type: Decision
title: Save As Folder uses a directory picker and checks the companion archive
description: "How a module becomes a loose folder, which save guards run and why a dotted directory is valid."
tags: []
status: stable
generated: { by: agdb/0.2.1, at: 2026-12-14T11:56:07Z }
touches: ["crates/mg-ui/src/lib.rs:Action::SaveAsFolderDialog", "crates/mg-module/src/folder.rs:check_new_destination", "crates/mg-ui/src/test_module.rs:module_name"]
asks:
  - How do I save a new module as a folder on Windows?
  - Why does Save As Folder refuse an empty directory?
  - How are plugins and claims checked for Save As Folder?
  - Why does Test Module keep .mod on a directory name?
fingerprint: v3-4bc97af6e3c9fc07.a4f49789eb0968ca.9cb751c26cfa2958.7bca2800b520dfff
created: 2026-12-14
author: August
---
File › Save As Folder… uses Dialogs::pick_folder and constructs ModuleLocation::Folder even for Castle.v2 or Castle.mod. The file picker for Save As may append .mod automatically. Its extensionless result still means Folder. Module::open recognizes a directory before interpreting a file named nasher.cfg. Test Module strips .mod only from an archive name.

A selection of the active folder uses Save, including claims. Copies use SaveAt. After plugin checks, before pending editors and side files are saved, check_new_destination requires a new or empty folder. An ordinary folder save may update matching resource names, so that writer alone cannot guard a copy. The default companion writer would also replace an existing same-name archive, including a case variant. Check its temporary and enabled backup paths too. To keep the original archive beside a new folder of the same stem, switch off writing the companion in General. See the save_as_folder tests in mg-ui/tests/app and the plugin refusal test.
