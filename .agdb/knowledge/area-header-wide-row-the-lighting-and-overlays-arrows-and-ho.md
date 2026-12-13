---
type: Gotcha
title: "Area header wide row: the Lighting and Overlays arrows, and how tests reach them"
description: "How the wide area header's arrows (Popover::unfolded_arrow) choose their rows, why the header opens them as its own popover, and what the test helpers do with a node named like its popover."
tags: []
status: deprecated
generated: { by: agdb/0.2.0, at: 2026-12-06T16:23:55Z }
touches: ["crates/mg-uikit/src/popover.rs:arrow_rows", crates/mg-uikit/src/header.rs, crates/mg-ui/src/area_view/header.rs, "crates/mg-ui/tests/app/common.rs:open_area_tool", "crates/mg-ui/tests/app/common.rs:header_holds_nth"]
asks:
  - "Where did Player's light and Fade Geometry go on the wide area header?"
  - Why does the Overlays arrow not show the Grid check row?
  - How do I open the Lighting arrow in a UI test?
  - "Why does header_holds check unfolded parts even when the popover's name is on the row?"
fingerprint: v2-479ba92200ec6646
created: 2026-12-06
author: augustaugur
---
- Ruling 2026-12-06 ("Toolbar: 1A..8A", docs/area-toolbar-proposal.md section 10). On the wide row (window from 2560) Lighting is `[L Lighting|v]`: the arrow hangs the shadow kinds + Quality, Player's light, Fade Geometry (all `folded_only`). Overlays is `[O|v] [G|M|A|T|W|R]`: the arrow hangs Subdivide + the two walkmesh checks; the six icons are one joined group (`join_unfolded`; Grid and Walkmesh are `unfolded_only_joined` parts told their corners by `JoinedAt`, held menus kept).
- **Which rows an arrow hangs** (`Popover::arrow_rows`): the `folded_only` rows MINUS any whose name is also a name on the row (`check_names`). Grid's check row is `folded_only` but stands for the `unfolded_only_joined("Grid")` part, so it is left out by name. `folded_only` alone does not mean "not on the row". Separators/headings are trimmed. No rows -> no arrow (and no width).
- **The header opens the arrow**, not the popover: `show_unfolded_with_arrow` hands back the arrow's response and the rest popover; `EditorHeader` runs it through its own `open`/`toggle_open`/`hung`, so keyboard focus-in, Escape, `Popover::any_open`, one-open-at-a-time and `HeaderRecord::open == "Lighting"` all work. `show_unfolded` alone keeps its own open state (for a popover outside a header). The rest popover gets `row.disabled()` when the switch disables rows (it has no switch of its own).
- **Tests**: the arrow is a node named "Lighting"/"Overlays" inside "Area header". `common::open_area_tool` clicks it for an `Unfolded` holder (so shadow rows in AREA_HOLDERS reach Lighting's arrow before the Shadows held menu: held menus have their own tests). `header_holds_nth` used to stop at `row.query_by_label(name)` and skip the unfolded parts; it now checks the arrow AND the parts. `close_area_popover` closes by clicking the arrow (record.open is "Lighting").
- Folded forms (Compact, Words) did not change; tooltips for the folded rows stay, the icon-alone ones use `PopCheck::unfolded_tip` ("Name: what it does", style guide).
- codemode gotcha: `edit()` in mcp__codemode__run_code is async; several un-awaited edits on one file race and silently lose changes. Await each, or use python/Edit.
