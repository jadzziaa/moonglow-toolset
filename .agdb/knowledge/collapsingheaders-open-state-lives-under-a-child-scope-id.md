---
type: Gotcha
title: "CollapsingHeader's open state lives under a child scope id"
description: "egui 0.37's CollapsingHeader makes its id inside a child ui, so looking its state up by ui.id().with(salt) never matches; the raw fields view had treated open items out of sight as closed."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T19:24:06Z }
touches: ["crates/mg-ui/src/gff_view.rs:ItemsInSight"]
asks:
  - "Why does CollapsingState::load return nothing for a header I drew?"
  - How does the raw fields view know which items are open without asking egui each frame?
  - Why were open GFF list items out of sight drawn as closed?
fingerprint: v2-64b516c17647a29b
created: 2026-11-28
author: augustaugur
---
egui 0.37's CollapsingHeader::show builds its id in a child ui: ui.scope_id().with(IdSalt::new("child")).with(IdSalt::new(salt)) (Ui::id is deprecated for scope_id). gff_view's old closed_out_of_sight looked it up under the parent's id, which never matched, so every item out of sight counted as closed (a pre-existing bug, fixed 28 Nov 2026).
Now ItemsInSight keeps its own set of open item indexes in egui temp memory under list.with("open items"); the first frame scans egui's memory once with the child-scope id; then items are drawn per frame with openness > 0 updating the set. Runs of closed items above the clip go in one add_space, those below in one step. A test that wants an item open must draw its header with .open(Some(true)) in a setup frame (a_long_lists_items_out_of_sight_are_passed_over).
