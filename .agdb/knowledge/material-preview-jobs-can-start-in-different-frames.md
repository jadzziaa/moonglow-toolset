---
type: Gotcha
title: Material preview jobs can start in different frames
description: How to test the order of plugin replies when starting the first worker takes the whole dispatch budget.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-27T03:58:50Z }
touches: ["crates/mg-ui/src/preview_values/mod.rs:Previews::dispatch", "crates/mg-ui/src/preview_values/mod.rs:Previews::receive", "crates/mg-ui/src/preview_values/tests.rs:completion_order_does_not_determine_material_precedence"]
asks:
  - Why can a second material preview still be waiting after the first frame?
  - Why does the material precedence test sometimes panic under load?
  - How can a test reverse preview replies without racing the worker?
fingerprint: v3-487cc677cb49cd57.77151e367464dbce.e0a01812d48fd9d2.c357c483fe7c9288
created: 2026-12-27
author: august
---
Starting the worker can take the whole snapshot budget. With two small jobs and room in the queue, one dispatch can still leave the second job waiting. A second full frame can accept a real reply and retire its ticket before the test supplies its own. Dispatch again without receiving, then deliver the replies in the chosen order. The next frame can safely drain the worker's stale replies.
