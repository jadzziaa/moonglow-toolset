---
type: Gotcha
title: Disabled commands can lose their tooltip in AccessKit
description: "How egui supplies tooltip descriptions, why Quick Open used to announce only the menu, and how to check the right control after scrolling."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T05:43:53Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-22T06:35:39Z }
touches: ["crates/mg-ui/src/quick_open.rs:hit_row", "crates/mg-ui/src/commands.rs:button", "crates/mg-uikit/src/controls.rs:tooltip", "crates/mg-ui/tests/app/icon_tips.rs:walk"]
asks:
  - Why does a grayed Quick Open command read only Edit even though its hover explains why?
  - How do I give disabled egui controls the same explanation for a screen reader and the pointer?
  - Why does the icon tooltip test find the next Outliner row?
fingerprint: v3-73bc7c5ff82db407.fb2b78c4ab75f99f.e40da7cc92304728.06e8b9bf8ddffb24.a85da0b1f40fcb5a
created: 2026-12-22
author: August
---
In egui 0.37, `Response::on_hover_text` supplies an accessible description even if the control is disabled, but only when a widget node already exists and has no description. `on_disabled_hover_text` displays a tip without setting that description. For a disabled menu button, give both hover calls the same reason. For a custom row with its own description, include the reason there too. Quick Open's grayed Redo used to say only “Edit” because the menu name claimed the description before the tooltip could supply “Nothing to redo.”

Check the AccessKit node as well as the actual hover in kittest. The Outliner's eye buttons can move after another row scrolls into view. A pass that collects the rectangles up front and checks only for nonempty hover text can count a neighbor's tip instead. Locate each eye again by name and check which kind its tip names.
