---
type: Decision
title: "Area header controls, menus and width checks"
description: "Where the area header puts each control and how the UI harness reaches it across tools, dock widths and hidden settings."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-13T13:51:29Z }
touches: [crates/mg-ui/src/area_view/header.rs, crates/mg-ui/src/area_view/controls.rs, crates/mg-ui/src/paint_mode.rs, "crates/mg-ui/tests/app/common.rs:area_tool", crates/mg-uikit/src/header.rs]
asks:
  - How do I click an area header control in a UI test?
  - Why do snap values disappear at wider widths?
  - "Where are Fade Geometry, shadow kinds and walkmesh settings?"
  - How do I compare the area toolbar at equal pane widths?
supersedes: [area-header-wide-row-the-lighting-and-overlays-arrows-and-ho]
fingerprint: v2-6c12917cb3c2daba
created: 2026-11-15
---
- BR106 keeps one "Area header" row. Measure the actual pane after docks and warnings. A 1280 window can give 947 points and 1600 can give 992. Previously ten Show shortcuts displaced both step values on the wider pane. Layout::new reserves both pairs using the longest steps (0.25 m and 180°), restores tool names and measures Scatter before allowing shortcuts. Compare tools at equal pane widths with row_at after the tool settles. Selecting tiles or objects can give the Right Dock a second column.
- The left side changes with the tool. Select Objects has snaps and Placing. Tiles gathers clipboard and tile commands. Paint keeps its mode and Brush, with Radius and Density or Gap at the top of Brush when compact. Ruler has Copy Measure and Clear. Terrain has the brush and Eraser.
- Show keeps All and None at every width. Lighting holds Fog and Player's Light. Scene begins with Fade Geometry. Lighting, Shadows, Overlays and Walkmesh use distinct faces and arrows. Their split forms use Yield::Never when chosen for the row and in_more otherwise. Extra shortcuts live outside the popovers so arrow_rows does not filter out matching checks. The header owns the open arrow and restores focus on Escape. A hidden face can still have settings in More. Walkmesh stays independent of Overlays.
- **One name per control**: `area_view/controls.rs` (`CONTROLS` with each control's `old` names; `read_hidden` maps a stored `hidden_area_tools` list's old names: Snap→Snap to Grid, Turn→Snap to Angle, Start→Show Start Location, All/None→Show All/Show None, Night→Day and Night, Lighting→Use Area Lighting, Walkmesh…→Walkmesh, Sounds/Ambient/Music→Play Placed Sounds/Play Ambient Sound/Play Ambient Music). Popover rows title case ("Sun and Moon Shadows", "Ground Walkmesh"). Combos: "Snap Grid"/"Snap Angle". The wide row's Lighting switch shows the word "Lighting" but is named "Use Area Lighting".
- **Right-click** = the control's menu (`header_menu::control_menu` via `mg_uikit::menu_groups`: settings in Edit, "Hide X"/"Show Every Control" in View, "Customize Header…" in Properties → Options › Area at "Header"). The header latches `HeaderOutput::item_at` (the kit records slot rects, incl. unfolded popover parts) at the secondary press, since the menu draws on later frames.
- **Toggles are commands**: `controls::Toggle` → `commands::Id::Header(t)`, id "area-<kebab name>", no default key; Quick Open matches `Row.also` (Aurora's name: Display Grid, Display Shadows, Render AABB Nodes, Show Merchants; Select Terrain/Paint Terrain for the tool keys). A run pushes to `AreaView::asked`, applied by the header before drawing.
- Shelf = "Area tools" group (not the Top Bar; `common::tool` still looks in the Top Bar), compass = "Compass" (Reorient Camera, Go to Start Location, Focus Selection, View the Whole Area). First-run card (`area_view/tour.rs`) only when `Moonglow::first_run_cards` (set by apps/moonglow), so tests never see it unless they set it; it lies over the drawn view (needs `area_harness`, not `area_ui_harness`).
- Tests: `common::area_tool(&mut h, name)` opens what holds a control (`header::records` + `AREA_HOLDERS`) and returns the node; `area_click` clicks and closes; `area_tool_shown` reads without opening. **Accesskit clicks don't reach the area header while a floating window with Cancel is open**: click by pointer on a part clear of it. `tip_at` reads a tooltip; `n.rect()` panics on nodes without bounds (filter `bounding_box().is_some()`).
- Overlays switch = `AreaView::hide_overlays` (kept in `Settings::hide_overlays`); read overlays through `AreaView::overlay(on)`.
