---
type: Decision
title: "Area header (M4 U3, reworked by TB-1..TB-8): how tests reach its controls, and its names"
description: "The area header 'Area header' after the toolbar rework of 2026-12-08: where each control lives by tool and width, the one name of each control (controls.rs), how common::area_tool/area_click reach popover rows, the right-click menus, and the pitfalls (accesskit clicks blocked under a window with Cancel)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-09T01:47:23Z }
touches: [crates/mg-ui/src/area_view/header.rs, crates/mg-ui/src/area_view/controls.rs, crates/mg-ui/src/area_view/header_menu.rs, "crates/mg-ui/tests/app/common.rs:area_tool", crates/mg-uikit/src/header.rs]
asks:
  - How do I click an area toolbar button in a UI test now?
  - "What is the area header's control called now (Snap, Turn, Night, Start)?"
  - "Where did Select Tiles, Paint, Reorient Camera and Go to Start Location go?"
  - Why does a test that clicks the area header do nothing while a floating window is open?
fingerprint: v2-f4ffef97b0e79fca
created: 2026-11-15
---
- The area's controls are the kit `EditorHeader` named **"Area header"** (`area_view/header.rs`). Since the toolbar rework (docs/area-toolbar-rework-proposal.md, TB-1..TB-8 all A, 2026-12-08): the left group opens with the label "Tool in Hand" (`Item::gives_way_first`: off the row first when short) and holds only what the tool in hand reads (Select Objects: Snap to Grid/Snap to Angle + Placing; Select Tiles: tile commands; Paint: its own; Ruler: Copy Measure, Clear Measure; Terrain: Brush in Hand, Eraser). The right group starts with **Show**: joined toggles + "Show All or None" arrow with Select Objects at full width; a popover button (`gives_way_first`, never in More) when compact or another tool is in hand.
- **One name per control**: `area_view/controls.rs` (`CONTROLS` with each control's `old` names; `read_hidden` maps a stored `hidden_area_tools` list's old names: Snap→Snap to Grid, Turn→Snap to Angle, Start→Show Start Location, All/None→Show All/Show None, Night→Day and Night, Lighting→Use Area Lighting, Walkmesh…→Walkmesh, Sounds/Ambient/Music→Play Placed Sounds/Play Ambient Sound/Play Ambient Music). Popover rows title case ("Sun and Moon Shadows", "Ground Walkmesh"). Combos: "Snap Grid"/"Snap Angle". The wide row's Lighting switch shows the word "Lighting" but is named "Use Area Lighting".
- **Right-click** = the control's menu (`header_menu::control_menu` via `mg_uikit::menu_groups`: settings in Edit, "Hide X"/"Show Every Control" in View, "Customize Header…" in Properties → Options › Area at "Header"). The header latches `HeaderOutput::item_at` (the kit records slot rects, incl. unfolded popover parts) at the secondary press, since the menu draws on later frames.
- **Toggles are commands**: `controls::Toggle` → `commands::Id::Header(t)`, id "area-<kebab name>", no default key; Quick Open matches `Row.also` (Aurora's name: Display Grid, Display Shadows, Render AABB Nodes, Show Merchants; Select Terrain/Paint Terrain for the tool keys). A run pushes to `AreaView::asked`, applied by the header before drawing.
- Shelf = "Area tools" group (not the Top Bar; `common::tool` still looks in the Top Bar), compass = "Compass" (Reorient Camera, Go to Start Location, Focus Selection, View the Whole Area). First-run card (`area_view/tour.rs`) only when `Moonglow::first_run_cards` (set by apps/moonglow), so tests never see it unless they set it; it lies over the drawn view (needs `area_harness`, not `area_ui_harness`).
- Tests: `common::area_tool(&mut h, name)` opens what holds a control (`header::records` + `AREA_HOLDERS`) and returns the node; `area_click` clicks and closes; `area_tool_shown` reads without opening. **Accesskit clicks don't reach the area header while a floating window with Cancel is open**: click by pointer on a part clear of it. `tip_at` reads a tooltip; `n.rect()` panics on nodes without bounds (filter `bounding_box().is_some()`).
- Overlays switch = `AreaView::hide_overlays` (kept in `Settings::hide_overlays`); read overlays through `AreaView::overlay(on)`.
