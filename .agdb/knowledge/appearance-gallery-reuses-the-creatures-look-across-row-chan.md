---
type: Gotcha
title: "Appearance Gallery reuses the creature's look across row changes"
description: How the Gallery avoids redrawing a filtered grid on a click while updating unsaved equipment and keeping the first background pictures alive.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-30T21:14:55Z }
touches: ["crates/mg-ui/src/model_view.rs:Thumbnails::creature", "crates/mg-ui/src/model_view.rs:make_thumbnails", "crates/mg-ui/src/appearance_gallery.rs:shown_rows", "crates/mg-ui/src/blueprint/creature.rs:needs_body"]
asks:
  - Why does clicking a filtered creature redraw every thumbnail?
  - "Why is a Human tile headless until I pick it, or still wearing old armor?"
  - Why does the creature gallery never finish background loading?
  - "When can Thumbnails::forget clear the creatures?"
fingerprint: v3-5d3a8e239904b7fc.20ef297c7cbd1ed9.9bc9fd169541dd66.86ca9c0983f4108b.2faff8df5339599b
created: 2026-12-30
author: august
---
A row supplies its own appearance. Comparing the whole UTC or placed creature makes a click refill the grid. Skipping just the appearance and portrait still misses ChallengeRating changes. The stock dragon filter drew 40 extra pictures per click, the goblin filter nine and a selected area's wolf filter four. Keep a row in the filtered-list key only if the missing-model filter would hide it.

Resolve DressedLook once per document path and revision, including worn items from their current editors. Compare the resulting look with the row zeroed plus TextureReplace, AnimationReplace and Material. A UTI edit can change the look without touching the creature. A tag edit cannot. If all body fields are absent, picture the parts a pick would add. Only the current row of an already part-based creature with no fields must stay bare, since clicking it makes no edit. A mixed selection can apply even that row. An explicit zero can mean a missing head.

Keep the ID for pictures already drawn and all those asked for this frame. A first batch read in the background can have left the waiting list before any picture is drawn. Losing its ID then restarts the work each frame. Thumbnails now owns both forms and looks, so forget clears both. A pruned ID is resolved again on demand. This replaces just the creature lifetime rule in ui-caches-after-the-adversarial-review-fix-u1-what-their-key.
