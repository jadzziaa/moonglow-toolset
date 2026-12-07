---
type: Decision
title: "Scale row of Properties: ScaleX/Y/Z with a view-only lock (issue 64)"
description: "What the Scale row of Properties does since issue 64: three axis fields with a lock, what each control writes, what Moonglow draws, and why Adjust Location keeps one field."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-07T08:19:35Z }
touches: [crates/mg-ui/src/blueprint/scale.rs, "crates/mg-area/src/edit.rs:scale_axes_fields"]
asks:
  - "Why does Properties show ScaleX, ScaleY and ScaleZ if the game ignores two of them?"
  - "When is the scale lock on, and does it write anything to the file?"
  - Why does Adjust Location or the scale handle even out ScaleY and ScaleZ?
  - How do I name or test the three scale fields and the mixed marks in kittest?
fingerprint: v2-229839717b086c90
created: 2026-12-07
author: augustaugur
---
## Decided (owner's ruling SC-1: B, SC-2: B)
- Scale row: slider (ScaleX, live preview) + lock, over fields ScaleX/ScaleY/ScaleZ. Lock on sets all three; off sets one. On as the row opens iff every object edited has x=y=z. Lock is egui temp data (frame + also), never in the file; it resets when the row was not drawn the frame before or the selection changes.
- Drawing unchanged: the client ignores ScaleY/Z (see visual-transforms note), VisualTransform::matrix uses scale.x. No Verify check.
- Adjust Location keeps one Scale field writing the three alike (Aurora parity; ruling named only the Properties row); area handle and wheel (scaled_by) splat from ScaleX too.
- scale_fields/scale_fields_over still compare ScaleX only (paint_mode and others rely on it); the row uses scale_axes_fields_over, which compares all three, so a locked edit to ScaleX's value still evens Y and Z.
- Only row:Scale is a [fields] key; the axis names are not renamed. Undo: "<row>" or "<row> Y".
- Layout: one line when the clip rect leaves ONE_LINE (540 pt), else slider + lock over three stacked fields. Not by available_width: a grid cell's is last frame's width.

## Watch out
- Two extra lines on an item's Appearance page broke blueprints.rs (a_weapon_s_parts_are_pictured_alone, color_lists_have_the_palettes_rows): the part pictures and color lists went below the fold.
- The slider is not on the label's line, so FieldLabels does not name it: labelled_by(label.id).
- The "≠" mark's accesskit label is overwritten: query it with query_all_by_value("mixed"), not "≠".
- The mark sits after the axis label; the axis grid needs ~19 pt gap when several are edited, and more overflows a 280 pt Right Dock.
