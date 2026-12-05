---
type: Decision
title: A small lift set by hand is marked MG_Lifted so the ground rule keeps it (review 5.16 AV4)
description: "Why area objects carry the Moonglow-owned GFF byte MG_Lifted, when it is set and cleared, and why the 0.25 m ground rule skips it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T15:09:55Z }
touches: ["crates/mg-ui/src/area_view.rs:lift_over", "crates/mg-ui/src/area_view.rs:hand_lift_edit", crates/mg-rules/src/placement.rs, crates/mg-module/src/palette_add.rs]
asks:
  - why does an object keep a small height above the ground after a move
  - what is MG_Lifted
  - where is the 0.25 m on-the-ground rule skipped
  - why do blueprints strip MG_Lifted
fingerprint: v2-d9e4550360255bbd
created: 2026-12-05
author: augustaugur
---
The owner ruled (review 5.16 Q2 = a) that a lift of 0.25 m or less set on purpose must survive the next move or copy, where `lift_over` used to treat anything within 0.25 m of the ground as standing on it.

The state lives in the object itself as a GFF byte `MG_Lifted` (`mg_rules::placement::LIFTED`, read into `AreaObject.lifted`), like `MG_Locked`: a per-object flag must survive save, reload and copy, so a UI-side set would not do.

- Set only by hand operations (`hand_lift_edit`, via `moves_command(.., hand: true)`: Raise, Raise/Lower to Surface, Drop onto Object, Adjust Location's Z, `append_object` placing on a low placeable) and only when 0 < lift <= 0.25 m; above 0.25 m the rule does not apply, so no mark is written.
- Cleared by Drop to Ground and whenever a hand move leaves the object elsewhere.
- `palette_add` strips it so blueprints made from placed objects never carry it.

Rejected: lowering the rule to 0.05 m (choice b) still loses deliberate 0.05-0.25 m lifts.
