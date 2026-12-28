---
type: Wiki Edit
title: "MDL ASCII Emitter Nodes: mass, bounce_co, m_isTinted and twosidedtex as the game draws them"
description: Ready-to-paste edit for the nwn.wiki MDL ASCII Emitter Nodes page, making mass, bounce_co, m_isTinted and twosidedtex precise from what the game client was seen to draw.
tags: [nwn-wiki, corrections]
status: draft
generated: { by: codex/gpt-6.3-astra, at: 2026-12-28T06:47:53Z }
resource: https://nwn.wiki/spaces/NWN1/pages/26738875/MDL+ASCII+Emitter+Nodes
sources:
  - id: proposal
    resource: ../wiki-proposal.md
  - id: findings
    resource: ../findings.md
  - id: page
    resource: https://nwn.wiki/spaces/NWN1/pages/26738875/MDL+ASCII+Emitter+Nodes
    title: "nwn.wiki: MDL ASCII Emitter Nodes, version 27"
  - id: particle-sides
    resource: ../research/notes_models.md
    title: B.20a Particles in the client
---

# MDL ASCII Emitter Nodes

https://nwn.wiki/spaces/NWN1/pages/26738875/MDL+ASCII+Emitter+Nodes, edit written against version 27. Unchanged on nwn.wiki as of the mirror's sync of 2026-10-26.

## Edit summary

mass, bounce_co, m_isTinted, twosidedtex: what they do in game, as measured from client screenshots.

## Change 1

**Find** (row mass): "Effectively the weight of the particles - positive values make the particle fall down, negative values make it float up"

**Replace with:** "Effectively the weight of the particles - positive values make the particle fall down, negative values make it float up. In testing, gravity on the particles is mass × 9.8 m/s² (a mass of 1 falls at 9.8 m/s²)."

## Change 2

**Find** (row bounce_co): "the degree of bounce a partical will have when it hits a static walkmesh and the Bounce flag is set"

**Replace with:** "the degree of bounce a particle will have when it hits a static walkmesh and the Bounce flag is set. In testing, a particle hitting the ground keeps 0.8 of its speed along the ground and 0.8 × bounce_co of its speed off it."

## Change 3

**Find** (row m_isTinted): "Will tint the particles to the ambient colour of the scene"

**Replace with:** "Will tint the particles by the light at the emitter: in testing, the area's ambient plus diffuse colour, plus any point lights, the same for every particle of the emitter"

## Change 4

**Find** (row twosidedtex): "If the particle is visible from both sides"

**Replace with:** "For Billboard_to_World_Z and Billboard_to_Local_Z, 0 shows only the front of the particle and 1 shows both sides. The front faces up for Billboard_to_World_Z and along the emitter's local Z axis for Billboard_to_Local_Z. Aligned_to_World_Z stays upright and turns to face the camera."

## How it was checked

`particles_look` in Moonglow Toolset's `crates/mg-corpus-tests/tests/client_render.rs` runs the game client offscreen with a scratch user directory. It saves screenshots for manual inspection. Measurements gave gravity of 9.80 m/s² for mass 1 and 4.83 for mass 0.5.

The original upright particles always faced the camera. Two further client runs placed the camera between pairs of horizontal white particles at 1 m and 4.5 m. Both lower particles were visible. Only the upper particle with `twosidedtex 1` was visible from below. Swapping the flags made the other upper particle visible in its place. A separate Local Z test turned two emitters away from the camera and found the same rule.[^particle-sides]

[^particle-sides]: [Model research notes, B.20a](../research/notes_models.md) give the client probes and their results.
