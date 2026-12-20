---
type: Fact
title: "The see-through order's fresh client test"
description: What supplies a static mesh’s alpha mean and why the dynamic card under water failed the color rule under fog.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T06:43:38Z }
touches: ["crates/mg-render/src/renderer.rs:see_through_order", "crates/mg-render/src/renderer.rs:bitmap_mean"]
asks:
  - Which image controls the order of a static material?
  - Why did row 11 of see_through_fresh fail under fog?
  - Does a bitmap have priority over materialname for sorting?
  - What shader does iwd01_water01 use?
fingerprint: v3-9706564dc2bedb8b.133cf0a615f30fe5.517c7b47db128bf0
created: 2026-12-01
author: augustaugur
---
December 1 tests of same-name MTRs and December 19 independent variations of the original bitmap, explicit materialname and texture0 agree. Order static meshes by the original bitmap image, including a TXI alphamean or BioWare DDS header. Use plain_mean to bypass an MTR named like the bitmap. A separate material may cover the whole image. Read its mean on a worker when other images are read there. The frame waits for both, even if a dynamic holder drew the same surface first. Uncolored PLT, absent bitmap and 24-bit TGAs went ahead of 0.6. Equal means remain undetermined.
The overlap test in see_through_fresh gave 0/0/0/0 mixed pixels for pairs 36–39 with fog. With only the fog result set to zero the same judge gave 0/580/0/609 three times in the client. The dynamic object is already drawn into the copy used by shiny water. See material_means and docs/findings.md for water at mesh alpha 1 and 0.7. Icewind Dale's iwd01_water01 in doiwd.hak uses fslit_nm. Its order tracks its DDS mean of about 0.924. All 48 readings of the stock material beside 0.90 and 0.95 agreed.
