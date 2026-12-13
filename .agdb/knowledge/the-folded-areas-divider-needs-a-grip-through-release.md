---
type: Gotcha
title: The folded Areas divider needs a grip through release
description: Why a folded Areas group saved the first motion instead of the final row count.
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-13T12:31:51Z }
touches: [crates/mg-ui/src/tree.rs, crates/mg-ui/tests/app/areas_height.rs]
asks:
  - Why does the divider disappear after moving up one row?
  - How do I reproduce a folded Areas drag saving the wrong height?
  - When should the Module tree keep a handle without a well?
fingerprint: v2-fd659f11d092571c
created: 2026-12-13
author: August
---
Fold Areas with the other groups hidden. Drag up eight rows in steps. At 1600 by 756 with 332 areas and no area tab, the old code kept 25 or 22 rows depending on the first step, instead of 18. The first step shows the groups, so there is no bottom bar. A folded group also has no WellFoot. Keep the same interaction ID through drag_stopped, project its guide from the row count, and never use the absent well as a short list limit. Use the press-time height when snapping back to the bottom so double-click can restore it. Test a move in the release frame and a later hover too.
