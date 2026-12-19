---
type: Decision
title: Creature part pictures use the lists and an isolated bare body
description: "How the creature part gallery fills its column and keeps the lists' choices, colors, independent sides, wide numbers and phenotype fallback."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T01:38:41Z }
touches: ["crates/mg-ui/src/blueprint/creature.rs:appearance_fields", crates/mg-ui/src/blueprint/part_gallery.rs, "crates/mg-ui/src/model_view.rs:Body"]
asks:
  - How does the creature body part gallery differ from the full Appearance Gallery?
  - Why do pictures of a torso show tattoos instead of equipped armor?
  - How do body part pictures keep the same custom models and fallback numbers as the lists?
  - How much height should the pictures use beside the creature part lists?
fingerprint: v3-ebc15bd1c64cf7df.86af0165054f4dd2.4ad17a19bc8ea0d0/b5defdab5609058e/78118c272de11355.93a531856979dc9c
created: 2026-12-19
author: august
---
In Creature Properties, Appearance offers pictures only for a body made of parts. Use the same per-prefix choices as the lists and the original indices of the visible fields. The project can rename or hide them. Armor and creatures share the gallery layout and keyboard handling. Armor can set both legs together. A creature changes one field and its EE twin via set_part. For a creature the zero choice draws nothing. For armor zero can still show a wearer's skin.

The picture key identifies the appearance, gender, phenotype, skin, hair and two tattoo colors, the slot and the full model number. A bare DressedLook with one part goes through the usual skeleton, default phenotype and PLT handling. Carrying the original equipment into the picture could hide the whole change, especially a helmet over a head. The separate Appearance Gallery still changes the whole appearance. The right foot uses ArmorPart_RFoot even on a creature.

Compare effective model numbers when marking different values. The EE twin can differ even if the narrow fields are both 255. In a mixed group a click on the highlighted picture or the dropdown's current row is an explicit choice for the whole group. A wheel bump past an endpoint is not.

For a real screenshot, set Appearance_Type to Human (6). The stock bandit and male commoner begin as single models. See the ignored creature_part_pictures and armor_part_pictures tests.

When the pictures sit beside the lists, use the full height down to the last dropdown. The original two rows left 176 points unused in a 1,300-point window. Take the list column's bottom after layout, subtract the gallery start after the wrapped buttons and mixed notice, and test the need for a scrollbar at full width. Keep the two-row minimum for short lists and stacked layouts. The resize test measures the actual scrollbar bottom against the last list.
