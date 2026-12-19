---
type: Decision
title: Creature part pictures use the lists and an isolated bare body
description: "Where Properties gets creature parts for the shared gallery and how its previews keep colors, independent sides, wide numbers and phenotype fallback."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T01:26:21Z }
touches: ["crates/mg-ui/src/blueprint/creature.rs:appearance_fields", crates/mg-ui/src/blueprint/part_gallery.rs, "crates/mg-ui/src/model_view.rs:Body"]
asks:
  - How does the creature body part gallery differ from the full Appearance Gallery?
  - Why do pictures of a torso show tattoos instead of equipped armor?
  - How do body part pictures keep the same custom models and fallback numbers as the lists?
fingerprint: v3-ebc15bd1c64cf7df.857c098b3918017a.4ad17a19bc8ea0d0/18eecace281d53cc/ec9ef308c77934ff.93a531856979dc9c
created: 2026-12-19
author: august
---
In Creature Properties, Appearance offers pictures only for a body made of parts. Use the same per-prefix choices as the lists and the original indices of the visible fields. The project can rename or hide them. Armor and creatures share the gallery layout and keyboard handling. Armor can set both legs together. A creature changes one field and its EE twin via set_part. For a creature the zero choice draws nothing. For armor zero can still show a wearer's skin.

The picture key identifies the appearance, gender, phenotype, skin, hair and two tattoo colors, the slot and the full model number. A bare DressedLook with one part goes through the usual skeleton, default phenotype and PLT handling. Carrying the original equipment into the picture could hide the whole change, especially a helmet over a head. The separate Appearance Gallery still changes the whole appearance. The right foot uses ArmorPart_RFoot even on a creature.

Compare effective model numbers when marking different values. The EE twin can differ even if the narrow fields are both 255. In a mixed group a click on the highlighted picture or the dropdown's current row is an explicit choice for the whole group. A wheel bump past an endpoint is not.

For a real screenshot, set Appearance_Type to Human (6). The stock bandit and male commoner begin as single models. See the ignored creature_part_pictures and armor_part_pictures tests.
