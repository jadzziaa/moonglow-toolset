---
type: Decision
title: "Armor part 0 and the browser's overridden copies (dansen9191)"
description: "Armor part 0 is valid and means 'no part' (the wearer's own body part is drawn); the resource browser lists every overridden copy via ResMan::every_copy, with gotchas around export, header layout and layers."
tags: []
status: stable
generated: { by: trail, at: 2026-10-22T00:00:00Z }
verified:
  - { by: codex/gpt-6.3-astra, at: 2026-12-16T11:30:54Z }
touches: [crates/mg-ui/src/browser.rs, crates/mg-ui/src/blueprint/item.rs, crates/mg-ui/src/blueprint/situated.rs, crates/mg-resman/src/lib.rs, crates/mg-module/src/table_layers.rs, apps/mg/src/main.rs, crates/mg-preview/src/creature.rs]
asks:
  - "Why is armor part 0 missing from the part list for belt, shoulder or robe, and how does situated::part_choices add it?"
  - My armor preview shows a bare arm and leg when parts are 0; is that a bug or intended?
  - "How do I view a resource copy that a hak overrides in the resource browser, and why store the layer label instead of the index?"
  - "Why did Export as Files overwrite the winning resource with a lower copy, and how is that avoided?"
fingerprint: v3-b03097e5decd49ce.7c4d5c185efeed5c/c5669fb9cd463ecb/6ca175fe6e1edd54.ec0765f06ab32b0a/0a031de7392a8523/8709308d1d872f8d.b5ab4ab1ebdbec98/bd97855a76d25a0a/a190a56713a36b6b.a739f9897341cf04/01c46a899862364f/7bb4d14b17fe8ea1.32081c7adad247d9/898b15549325e4a5/446075226395b28c.29f80ba2fb92c65d/4833f865c98e8e1c/69ff66fd08df3f21.9a0f2628c6d8dc4a/ee878f78f505c2be/80f806a898ca5851
created: 2026-10-22
author: August
---
## Decided
- An armor's part 0 is valid and means no part: worn, the game draws the wearer's own body part there (seen in the client: creatures_look with MG_WORN=1 MG_PARTS=LBicep=0,... gives a bare arm and leg). 'Invisible' needs the creature's own part at 0 too. The previews already did this (creature.rs: worn > 1 || own <= 0); don't change them to draw nothing.
- The armor part lists are parts_*.2da rows with an ACBONUS (Aurora's rule), plus 0 first: situated::part_choices, shared with the creature's body parts. Most game tables leave row 0's ACBONUS blank (not belt, shoulder, robe), which is why 0 was missing.
- The resource browser lists every copy (ResMan::every_copy; ResMan::copies and get_in for one), each overridden copy under the copy the game reads, opened as Tab::ResourceCopy { key, layer label }. The label, not the layer index, is kept: viewed is cleared on load_order_changed, and indices move when haks are added. A 2DA copy is shown with table_layers::layered_from(start) so From/Rows from work from that copy down.
- mg which lists every copy and takes --module (module_resman); before it read the game's layers alone, so it could never answer a hak question.

## Watch out
- Resources exports the winning copy to name.ext and the lower copies to layer folders. Both the filtered list and the selected rows include those lower copies when shown and chosen for export. Check the batch for duplicate destinations after sanitizing layer names. See browser.rs plan_export.
- A long line in the read-only view's header row pushes Copy to Module out of the window and kittest's click lands nowhere (no error): the 'overridden by' note is on its own line.
- The game's own KEY layers override each other (key:nwn_retail over key:nwn_base), so many game resources have an overridden copy even without haks.
- The worktree shell guard refuses 'flock ... cargo test' and heredocs: put such commands in a scratchpad script.
