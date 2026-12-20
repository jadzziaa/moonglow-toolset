---
type: Gotcha
title: "Measure a filtered dropdown with the app's button spacing"
description: Why a bare egui harness changes width when the Filter field gets text and the Toolset does not.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-19T21:04:30Z }
touches: ["crates/mg-ui/src/widgets.rs:a_long_list_keeps_its_width_while_scrolled_and_filtered"]
asks:
  - Why did a filtered dropdown grow only in an egui test?
  - Which setup measures the Clear button accurately in a dropdown?
  - How do I exercise the long-list width report without the game?
fingerprint: v2-814bb9a14a2a6a61
created: 2026-12-19
author: august
---
Install FieldLabels and apply mg_uikit's theme before measuring. The Filter field budgets space for the Clear button. The default egui test style put that button two points farther out than expected. With Moonglow's spacing, the pictures and measured widths agreed before and after filtering at 100%, 125%, 150% and 175% on Linux. The retained test hovers, sends 40 wheel events over 1,440 frames at 125%, verifies the first row has scrolled out, filters 200 choices down to one and checks 60 more frames. The builder's own Windows display still needs a native check.
