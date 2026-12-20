---
type: Gotcha
title: Reading Steam library paths and Beamdog settings during game discovery
description: "A single odd byte could hide all the libraries, including a second drive whose folder uses ordinary letters."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T08:03:40Z }
touches: ["crates/mg-resman/src/install.rs:steam_libraries", "crates/mg-resman/src/install.rs:beamdog_roots"]
asks:
  - Why is a game on my second drive not found?
  - Can Steam name a library with non-UTF-8 bytes?
  - Why is the default Beamdog folder used despite settings.json?
fingerprint: v3-02ad31bf86a94ec1.ac7fca8fd5897d81.174612dad16c71d5
created: 2026-12-19
author: august
---
Probe used to read the entire VDF as UTF-8. A single byte in a label could hide every library. Read bytes and retain path bytes on Unix. Elsewhere reject just the individual path if it is not UTF-8. Do not silently substitute a different filename. Read all quoted pairs on a line, skip comments, handle the old numbered pairs as well as path, and stop at an unfinished string. Beamdog settings may begin with one UTF-8 byte order mark. Keep the JSON reader strict after removing it.

On December 19, 2026 the CLI passed 60 bwrap trials on the workbench. Bind a read-only game inside each temporary library, cover only data/prt with a fresh tmpfs and give each candidate its own count of test portraits. The portraits layer in mg layers --json identifies the chosen library. Set an isolated HOME, no real game user directory, no inherited NWN_ROOT and a decoy last library. Steam, GOG and Beamdog layouts were simulated. This does not establish where a particular installer writes.
