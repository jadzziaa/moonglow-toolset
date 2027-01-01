---
type: Gotcha
title: File access errors for missing haks
description: How to keep the system error for a missing hak without stopping the search or losing NWSync content.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2027-01-01T19:08:32Z }
touches: ["crates/mg-resman/src/install.rs:GameInstall::hak_in", "crates/mg-resman/src/install.rs:GameInstall::hak_not_found", "crates/mg-module/src/lib.rs:Module::stack"]
asks:
  - Why does a hak in a linked folder show as not found when I can see the file?
  - Where do the Log and mg haks get the error for a missing hak?
  - Should a blocked user hak folder stop the module from opening?
fingerprint: v3-b78dd41d5a4101a4.a5f5563f1b70a110.85137e4d55ba2444.949753b228371df7
created: 2027-01-01
author: august
---
Path::is_file returns false for an access error as well as an absent file. Use metadata to keep the first error other than NotFound while checking the exact file name. A later file in the search order can still match.

Keep a failed lookup in the list of missing names. Module::stack can satisfy one from NWSync. GameInstall::hak_not_found checks the names that remain and supplies the Log, the CLI and the hak report with a common message. A failure to open a file that was found is a separate archive error. A folder listing alone cannot distinguish these cases.
