---
type: Gotcha
title: Malformed tileset cases can leave Linux server core dumps in the installation
description: Why a passing engine test can create core files beside nwserver-linux even with a throwaway user directory.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-20T05:27:17Z }
touches: [crates/mg-corpus-tests/tests/engine_tileset_holes.rs, crates/mg-corpus-tests/Cargo.toml]
asks:
  - Why does the game folder change after passing tests?
  - Which engine tests deliberately trigger SIGABRT?
  - How can the tileset tests leave the installation unchanged with core dumps enabled?
fingerprint: v3-20047a31392fcab3.539549ec524cbd35.166ea8e1c8d4d331/0da7ddb54cebab32/a4de1b0e63e15c50
created: 2026-12-20
author: august
---
The Linux server starts in its own binary directory. With a relative core pattern and an unlimited core size, the kernel wrote a file there when the server aborted. A scratch user directory only redirects the game's own writes. The all-LF and mixed-line tests together exercised eight aborts in the installed version.

Before launching these servers the Linux test binary sets its soft core size to zero with rustix. Leave the hard limit and ordinary Toolset processes alone. In isolated scratch installations with the same nonzero limit, the old all-LF case made a core file and the revised one made none. Both observed the same abort. Check file inventories before and after the whole suite. Use a zero core limit on the runner too.
