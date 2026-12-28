---
type: Wiki Edit
title: "Area Lighting: fixed main light radii, and a skybox does not change the fog"
description: Ready-to-paste edit for the nwn.wiki Area Lighting page, saying the game draws tile main lights with fixed radii colored from lightcolor.2da, and that the fog is the same with or without a skybox.
tags: [nwn-wiki, corrections]
status: draft
generated: { by: codex/gpt-6.3-astra, at: 2026-12-28T06:41:59Z }
resource: https://nwn.wiki/spaces/NWN1/pages/38174907/Area+Lighting
sources:
  - id: camera-fog
    resource: crates/mg-area/src/scene.rs
    title: Camera distance, fog amount, and skybox checks in the_fog_starts_nearer_for_a_nearer_camera
  - id: proposal
    resource: ../wiki-proposal.md
  - id: findings
    resource: ../findings.md
  - id: page
    resource: https://nwn.wiki/spaces/NWN1/pages/38174907/Area+Lighting
    title: "nwn.wiki: Area Lighting, version 7"
---

# Area Lighting

https://nwn.wiki/spaces/NWN1/pages/38174907/Area+Lighting, edit written against version 7. Unchanged on nwn.wiki as of the mirror's sync of 2026-10-26.

## Edit summary

The game fixes the main light radii at 10 m and 5 m. The colors come from `lightcolor.2da`. A skybox does not change the fog.

## Change 1
**Find** ("Main Lights 1 / 2"): "the positions and strength of the light determined by the MDL."

**Replace with:** "the positions of the lights determined by the MDL."

## Change 2
**Find** (the same section's list): "Strength (radius) set in the MDL" and "Color set by tile properties"

**Replace with:** "Radius fixed by the game: 10 for main light 1 and 5 for main light 2, whatever the MDL's light node says (see Model Special Nodes)" and "Colour set by tile properties, from the RED, GREEN and BLUE columns of lightcolor.2da"

## Change 3
**Find** ("Source Lights 1 / 2"): "coloured to what is set on the tile."

**Replace with:** "coloured to what is set on the tile, with a radius of 7."

## Change 4
**Find** (table row "Fog Clip Distance"): "but is extended by the Sky Box setting and fades into the bottom of the skybox in more wide open areas by another 90M on top of this setting."

**Replace with**

> A Sky Box does not change the fog. Fog ends at the Fog Clip Distance. It starts at the smaller of (camera distance + 10 − Fog Amount) and (Fog Clip Distance − 1), in meters. Measure camera distance from the player. Fog remains on at Fog Amount 0.

## Change 5
**Find** (table row "Sky Box"): "If added this extends the fog clip distance (90M), and can change"

**Replace with:** "If added this can change"; then add at the end of the cell: "It does not change the fog (see Fog Clip Distance)."

## How it was checked

The client tests `light_uniforms_match_the_client` (seven cases),
`fog_uniforms_match_the_client`, and `night_fog::fog_start_follows_the_camera`
read the light radii, colors, and fog distances from the game shaders.

With Fog Amount 12 and a clip of 45 m, fog starts at 18 m for the
20 m entry camera. At 5.5 m, it starts at 3.5 m. The end stays at
45 m with or without a skybox. The checks do not measure how far the
game draws geometry.
