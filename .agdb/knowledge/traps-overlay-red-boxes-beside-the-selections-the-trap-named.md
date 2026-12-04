---
type: Decision
title: "Traps overlay: red boxes beside the selection's, the trap named in the readout"
description: "How the area header's Traps overlay finds trapped doors and placeables, draws their boxes, names the trap, and where the game's color came from"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T21:46:00Z }
touches: ["crates/mg-ui/src/area_view.rs:object_boxes", "crates/mg-area/src/values.rs:Trap", crates/mg-ui/src/area_view/header.rs]
asks:
  - how are trapped doors and placeables shown in the area view
  - what color does the game use for a detected trap
  - why is the trap named in the readout and not a tooltip
  - why does the boxes cache key have traps
fingerprint: v2-76f0e6948713ddde
created: 2026-12-04
author: augustaugur
---
values::Trap::read (Door or Placeable with TrapFlag != 0: TrapType, TrapDetectDC, TrapDisarmDC) fills values::Object::trap and AreaObject::trap, so a GIT edit (revision) redraws it. object_boxes takes Lit { selection, show, traps }: with traps (view.overlay(view.traps), so the Overlays switch hides it), a trapped object not selected gets a BoxCopy with the selection's edge and width in TRAP_COLOR (255,0,0), drawn after the markers and before the selection; has_box is bypassed for it since placeables drawn in the scene have no box otherwise. BoxesKey has traps: the kept boxes are rebuilt when it changes. Color: nwn.wiki Colour Tokens (Trapped placeable ff0101) and 1.69 notes (nwnplayer.ini [Trap Colors] HostileColor=255,0,0, FriendlyColor green for your party's traps); the client was not run. The area view has no hover tooltip on objects, so AreaView::trap_under (pick + traps.2da TrapName via TLK, else Label) appends 'Trap: NAME (detect DC n, disarm DC n)' to the readout line in red; parentheses because TLK names contain commas ('Holy Trap, Average'). Settings::area_traps, off by default; Traps is in AREA_TOOLS (hideable) and common.rs's Overlays list for area_tool. The wide row's middle became a control, so area_view.rs's right-click test aims left of the lighting group.
