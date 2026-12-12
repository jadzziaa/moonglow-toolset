---
type: Gotcha
title: "A filtered tree opens its matches once per change, with folds of its own while searching"
description: "Why a search must not set a tree's categories open every frame, the pattern Moonglow's filtered trees use instead (widgets::text_changed plus search-only fold ids), and the kittest traps met testing it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T19:31:44Z }
touches: [crates/mg-ui/src/blueprint/item.rs, crates/mg-ui/src/blueprint/picker.rs, "crates/mg-ui/src/widgets.rs:text_changed", crates/mg-ui/tests/app/filtered_folds.rs]
asks:
  - "Why can't I fold a category while the search has text?"
  - How should a filtered tree open the categories its search finds?
  - Why does a kittest Node rect() panic with every egui node should have a rect?
  - Why does type_text in a kittest test not change a search field?
fingerprint: v2-55ac7040f8a9de2c
created: 2026-12-12
author: August
---
A builder could not fold categories in an item's Available Properties while its search had text: `blueprint/item.rs` called `set_open(true)` on every matching kind every frame, so a click on a kind (or Left) was undone the next frame. The item palette picker of Inventory pages (`blueprint/picker.rs`, `flatten` and `Tree::branch`) forced the same.

The pattern the module tree (`tree.rs`), the Right Dock palette (`palette_view.rs`) and now these two use:
- open the matches once per change of what is typed: `widgets::text_changed(ui, id, text)` (include anything else whose change should reopen, as the palette's `said` does with the kind and custom palette);
- give the folds while searching ids of their own (item.rs: `("branch", searching, path)`; picker.rs: `state_id.with("searched")` as the salt; terrain gallery: `searching` in the id), so clearing the search brings back the folds from before it, as the manual says of the palette. The keys (`tree_keys`'s fold_id) and the flattened rows must use the same ids as the drawn rows.
- Find in Palette's reveal still forces the way to its blueprint open; it is transient.

Test traps (`tests/app/filtered_folds.rs`): `Node::type_text` does nothing without focus, so click the field first after a click elsewhere took the keys; `query_all(by())` with no predicate includes the root, whose `rect()` panics ("Every egui node should have a rect"), so filter on `accesskit_node().bounding_box().is_some()` first; "Fireball" is also an On Hit Cast Spell choice, so a check of Cast Spell's fold needs "Fireball (10)".

A keyed list's outline (`ListKeys::end`) goes around `list_keys::taken(&out)`, not `out.inner_rect`: egui's `ScrollAreaOutput::inner_rect` is the room given before the shrink (its whole `max_height`), and the shrunk rect is kept only in the area's private state, so a short list's outline ran over what is under it. `taken` cuts the height to `content_size.y`, which is egui's own shrink; an area with `auto_shrink` y false takes `inner_rect` (choice_list takes the flag with the area, since egui cannot be asked). Restoring files with `tar xf` keeps their old mtimes, and cargo then does not rebuild: touch them.
