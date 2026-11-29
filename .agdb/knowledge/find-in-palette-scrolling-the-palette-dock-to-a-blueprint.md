---
type: Gotcha
title: "Find in Palette: scrolling the palette dock to a blueprint"
description: "How the area view's and Outliner's Find in Palette selects and reveals a blueprint in the Palette dock, why its scroll is unanimated, and why a test's module blueprint needs the custom palette rebuilt."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T14:26:32Z }
touches: ["crates/mg-ui/src/palette_view.rs:find_in_palette", "crates/mg-ui/src/palette_view.rs:Tree::scroll_how", crates/mg-ui/tests/app/find_in_palette.rs]
asks:
  - Why does a palette row scrolled to with scroll_to_me end up out of sight a frame later?
  - How do I select and scroll to a blueprint in the Palette dock from code?
  - Why is a blueprint I set in a test module missing from the custom palette?
  - Where does Find in Palette for placed objects live and how does it end?
fingerprint: v2-6b0b3c0e332f5bf9
created: 2026-11-29
author: augustaugur
---
## How it works
- `palette_view::find_in_palette(app, kind, template)` picks the source (the Custom palette where `palette(app, kind, true)` has a row for the resref, else Standard), sets `kind`, `custom`, `selected` (the blueprint is then in hand: a click in the area view places one), clears the search only when the dock's own `found()` lacks it, mirrors `palette_type`, `palette_custom` and `palette_search` into the settings (the first draw's restore would overwrite the view otherwise) and stores `PaletteView::finding`. `find_placed_in_palette` reads the template from the GIT (`kind.resref_field()`: a store's is `ResRef`), for the module tree and the Outliner, whose views may be closed.
- The draw resolves the path against the nodes actually drawn (grouped or not), sets the keys' cursor `At` (with the same grouping, or the Tree drops it) and `reveal`, opens the path through `.open(...)` beside `arrives_in`, and keeps the request until the row is drawn wholly inside the clip, at most 60 frames.

## Watch out
- The keys' reveal scrolls with egui's animation. For Find in Palette that ended the request mid-animation: the row was seen in sight in one frame and the animation carried the list on, out of sight. `Tree::scroll_how` scrolls Find in Palette's row to the middle with `ScrollAnimation::none()`; the keys keep the style's animation.
- The custom palette is the module's `<type>palcus.itp` plus blueprints changed since the module was saved. A blueprint written with `set_gff` before the module is saved and opened is in neither, so a test fixture rebuilds the palette (`mg_module::palette::rebuild_custom_palette`) and sets it, as Aurora's save would.
- `right_dock_rect` (tests' common) panics while the dock is folded: use `app.right_dock_rect()` in an `until` predicate.
