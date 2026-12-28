---
type: Wiki Edit
title: "Render Distance with Fog and Skyboxes: a skybox does not change the fog"
description: Draft correction for Render Distance with Fog and Skyboxes. The skybox does not change the fog, and the camera distance affects where fog starts.
tags: [nwn-wiki, corrections]
status: draft
generated: { by: codex/gpt-6.3-astra, at: 2026-12-28T06:41:59Z }
resource: https://nwn.wiki/spaces/NWN1/pages/38175000/Render+Distance+with+Fog+and+Skyboxes
sources:
  - id: camera-fog
    resource: crates/mg-area/src/scene.rs
    title: Camera distance, fog amount, and skybox checks in the_fog_starts_nearer_for_a_nearer_camera
  - id: proposal
    resource: ../wiki-proposal.md
  - id: findings
    resource: ../findings.md
  - id: page
    resource: https://nwn.wiki/spaces/NWN1/pages/38175000/Render+Distance+with+Fog+and+Skyboxes
    title: "nwn.wiki: Render Distance with Fog and Skyboxes, version 5"
---

# Render Distance with Fog and Skyboxes

https://nwn.wiki/spaces/NWN1/pages/38175000/Render+Distance+with+Fog+and+Skyboxes, edit written against version 5. Unchanged on nwn.wiki as of the mirror's sync of 2026-10-26.

## Edit summary

Separate fog distance from geometry draw distance. Include the effect of camera distance on the start of fog.

## Change 1

**Find** ("With Skybox"):

> This increases the fog clip distance value by 90M.

**Replace with:**

> A skybox does not change where fog starts or ends. Fog ends at the Fog Clip Distance. It starts at the smaller of (camera distance + 10 − Fog Amount) and (Fog Clip Distance − 1), in meters. Measure camera distance from the player.

## How it was checked

The client tests `fog_uniforms_match_the_client` and
`night_fog::fog_start_follows_the_camera` read `fogStart` and `fogEnd`
from the game shader. They cover camera distances from 5.5 to 25 m.
With a clip of 45 m and Fog Amount 12, fog starts at 18 m for a camera
20 m from the player. It starts at 3.5 m for a camera 5.5 m away.
The end stays at 45 m with either skybox setting.

These tests do not measure geometry draw distance. The 90 m figure
comes from the wiki page.
