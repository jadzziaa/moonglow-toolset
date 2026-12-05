---
type: Gotcha
title: Perf tests that click the tree or wheel the pages fall behind layout defaults
description: "Why world_perf and frame_perf's pages walk broke in 5.x, and how to see where frame_perf stopped."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T09:25:12Z }
touches: [crates/mg-ui/tests/world_perf.rs, crates/mg-ui/tests/frame_perf.rs]
asks:
  - Why did world_perf not find the Items group in the module tree?
  - "Why did frame_perf's creature pages stop short of Comments?"
  - "Does the wheel over a creature's Description stop the pages for a builder?"
  - Why do node queries in frame_perf show an older layout than the app state?
fingerprint: v2-261bf27b249c3c31
created: 2026-12-05
author: augustaugur
---
world_perf failed at 'Items (' because the Areas group is opened out by default (c78d14ba6) and the world's 300 areas hide the groups under it; the test sets settings.areas_height = Fit, as module_panel's tests do. frame_perf's pages_scrolled wheeled at PAGE_LIST + 12 after the page list became a 32-point rail (fccbc23e6): the pointer sat on the fields and a list (Feats) held the wheel, which is how egui scroll areas behave (a builder's wheel over a Description box goes on; checked in an app test). It now takes the point from the rail's rect. While frame_perf's frames() runs ctx.run_ui itself, the harness's accesskit tree and h.render() show an older layout: read the app's state (blueprint_pages), not nodes, to see where it stopped. The 'grown again (a drag's frame)' line in grass_frames_at_144 is a println with no budget (0.7 ms when it landed in 4bdb6804c, about 13 ms at 5.16).
