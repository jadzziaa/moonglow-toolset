---
type: Decision
title: "BR91: Walkmesh its own header popover, wide-row Shadows a nested split popover"
description: "BR91: Walkmesh its own header popover outside the Overlays switch; wide-row Shadows a split popover (show_unfolded inside Lighting's unfolded_only part); kit Popover::hung_only"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-09T13:24:00Z }
touches: [crates/mg-ui/src/area_view/header.rs, crates/mg-uikit/src/popover.rs]
asks:
  - Why does the Overlays switch not hide the walkmeshes?
  - "How is the wide row's Shadows split button built?"
  - Why does header_open not report the Shadows popover in tests?
  - "What does Popover::hung_only do?"
fingerprint: v2-d53bb641ac85bb34
created: 2026-12-09
author: augustaugur
---
Owner's request BR91 (5.22.0): Walkmesh is its own popover item (switch 'Show Walkmesh', rows Ground/Object Walkmeshes) after Overlays; drawn whatever the Overlays switch (walkmesh_overlay and object_walkmesh_overlay read view.walkmesh directly; open question to the owner, default A). Wide-row Shadows: Lighting's unfolded_only part calls shadows_popover(..).show_unfolded(ui), a self-contained popover with switch 'Show Shadows' and arrow 'Shadows'; its open state is the kit's own (show_unfolded id), not the header's record, so header_open() in tests is None for it: check the arrow's is_expanded. Lighting's Shadows rows are hung_only so its arrow does not repeat them. Names: switch 'Show X', arrow X, as Overlays; header_menu::control_of maps SHOW_SHADOWS and SHOW_WALKMESH. Tests: after set_size, settle before area_click, or clicks land on stale rects.
