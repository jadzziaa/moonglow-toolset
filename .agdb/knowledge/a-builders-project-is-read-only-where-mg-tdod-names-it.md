---
type: Gotcha
title: "A builder's project is read only where MG_TDOD names it"
description: "How tests reach a builder's project folder, and why no path to it may be in the code"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T02:38:10Z }
touches: ["crates/mg-testkit/src/lib.rs:builder_project"]
asks:
  - "How does a test read TDoD's project?"
  - Why does no_source_has_a_path_to_the_builder_s_project fail?
  - What is MG_TDOD?
fingerprint: v2-93fe45ec455525e1
created: 2026-11-30
author: augustaugur
---
A test that reads a builder project (the folder MG_TDOD names) must get it from mg_testkit::builder_project: no default, so an unasked run reads nothing. A whole `--ignored` run of mg-ui screens or app used to open it by a path in the code, which a check of commands cannot see. A path with the folder name, or a join("..") out of builder_hak_dirs(), fails mg-testkit no_source_has_a_path_to_the_builder_s_project; text-only lines are in its NAMED list (file and exact text). Lines exempted there are with the owner: do not add to them to get a path through.
