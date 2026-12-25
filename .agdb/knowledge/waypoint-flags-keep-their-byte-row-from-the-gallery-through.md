---
type: Gotcha
title: Waypoint flags keep their byte row from the gallery through the wizard
description: "How waypoint pickers use STRREF, LABEL, and RESREF while preserving row numbers and an editable wizard choice."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-25T06:44:17Z }
touches: ["crates/mg-ui/src/appearance_gallery.rs:Kind::choices", "crates/mg-ui/src/blueprint/waypoint.rs:waypoint_appearance", "crates/mg-ui/src/blueprint_wizard.rs:BlueprintWizard::given", "crates/mg-ui/src/open_in_viewer.rs:folder_plan"]
asks:
  - Why does a custom waypoint flag wrap to row zero or disappear from the picker?
  - Why did Finish put the flag back after I changed it in the Waypoint Wizard?
  - How can the gallery show a waypoint in Viewer when it cannot read UTW?
fingerprint: v3-33a585210728d24a.7927004c0b68d4a5.325b945c21e457e6.25834460f3784a66.26bfa892021619c5
created: 2026-12-25
author: August
---
The waypoint Appearance field is a Byte on both a blueprint and an instance. Use the original waypoint.2da row, even when blank rows, missing models, or a filter leave gaps. Remove rows above 255 before judging missing models or sorting by name. Casting 256 to a byte silently selects row 0. The stock list is shorter than the usual threshold for a Filter field.

STRREF supplies the name with LABEL as fallback. RESREF names the flag model. The gallery can send that model and its dependencies to Viewer, which cannot open UTW files.

A double click gives the Waypoint Wizard a starting flag. Seed the editable appearance field directly. Fields in the wizard's given list are applied after the wizard builds the blueprint, so leaving Appearance there would undo any later pick.
