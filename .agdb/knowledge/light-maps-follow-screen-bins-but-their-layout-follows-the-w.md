---
type: Decision
title: Light maps follow screen bins but their layout follows the whole plan
description: Why a camera turn can uncover a stale shadow tile and why culling a caster by its own visibility is unsafe.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-23T09:51:51Z }
touches: ["crates/mg-render/src/shadow.rs:cast_lights", "crates/mg-render/src/shadow.rs:bins", "crates/mg-render/tests/render/frame_data.rs:light_maps_follow_the_receivers_back_on_screen"]
asks:
  - Can a map skip a redraw when its caster is off camera?
fingerprint: v3-569d3df3b986bcf8.e289a724049d2056.907f1063cc2b3675.780a626c90b559ba
created: 2026-12-23
author: august
---
A caster outside the camera can darken a visible surface. Use the same screen squares that feed the darkening pass to find maps without readers. Keep scheduling and atlas resolution based on the whole plan. A new planned key starts undrawn even if its tile still contains an old shadow. Render it on the first frame that samples the tile. The ring test checks a narrow view, widening, a changed caster outside the view and return against a full draw.
