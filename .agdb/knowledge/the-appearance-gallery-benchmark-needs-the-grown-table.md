---
type: Gotcha
title: The Appearance Gallery benchmark needs the grown table
description: How to compare the isolated gallery run with the full blueprint benchmark at the same row count.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T14:21:14Z }
touches: ["crates/mg-ui/tests/frame_perf.rs:blueprint_editors_at_scale"]
asks:
  - Why does filtering frame_perf change the number of creature rows?
fingerprint: v2-15ff17244c1d7174
created: 2026-12-22
author: august
---
In `blueprint_editors_at_scale`, the persistent world starts with 17,100 rows in appearance.2da. The tables comparison grows it to 30,000. Previously, selecting the Appearance Gallery alone skipped that setup. The isolated test still passed with 17,100 rows, and at 3440 × 1400 it scrolled for 42 frames instead of 58.

The tables comparison and the gallery now share the setup. The gallery alone skips the timed comparisons with small tables. Compare the printed row count, view width, and scroll length under the exclusive quiet lock. The gallery-only run and the complete benchmark both reached 30,000 rows in 58 scroll frames at 3440 × 1400. The tables-only run omitted the gallery. Time to finish the pictures in sight is separate from the time to scroll.
