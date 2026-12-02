---
type: Decision
title: Properties forms take the page rail at every width (ruling of 2 December 2026)
description: "Why form_pages::list always draws PageRail (LIST_UNDER gone), how the rail marks pages in view, and the test fallout of the 118 points it gave the pages."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T20:54:23Z }
touches: [crates/mg-ui/src/form_pages.rs, crates/mg-uikit/src/pages.rs, crates/mg-ui/src/properties_panel.rs, crates/mg-ui/src/blueprint/item.rs]
asks:
  - Why does a blueprint window show icons instead of the page list?
  - Where did LIST_UNDER go?
  - "Why is a composite item's color box named Top color?"
  - Why do form widths in tests differ by 118 points?
fingerprint: v2-c14151ee00e937e4
created: 2026-12-02
author: augustaugur
---
Owner's rulings 2026-12-02 (forms: all as recommended): 'sections: icons always' — form_pages::list always draws mg_uikit::pages::PageRail (32 wide) for the blueprint windows, a placed object's window, Module and Area Properties; LIST_UNDER and the 150-wide PageList are gone there. Options keeps its PageList ('options pages: keep the words'). The rail got PageRail::pages_in_view: a 2 px line_soft mark at the rail's LEFT EDGE level with each other page in view (not inside the 24 px button: tests that matched marks by row.contains(center) had to match by y and m.right() <= button.left()). Classes got a new glyph (icons.json 'class': Lucide's shield with two rank chevrons) distinct from Appearance; properties_panel tests hold that no form repeats an icon. Fallout of the 118 points: FormColumns goes two columns from a 1000 window (was 1110) and three at 1500; Module Properties' docked rail also has 24 px 'Basic' buttons, so tests finding 'the panel's rail' by width close Module Properties first. A wider item page drew the Appearance page's composite part rows out of view in a newly drawn frame, where FieldLabels' geometry walk could not name the second (color) box and kittest's a11y check failed: the color box is now named '<part> color' explicitly (pictured's spoken arg).
