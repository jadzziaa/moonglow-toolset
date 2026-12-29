---
type: Decision
title: Search the portraits that a picker offers
description: "How Select Portrait and the Creature Wizard keep the original table row through a search, including repeated names."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-29T00:22:02Z }
touches: ["crates/mg-ui/src/blueprint/situated.rs:find_portrait", "crates/mg-ui/src/creature_wizard.rs:portraits_kept", "crates/mg-ui/tests/app/appearance_tab.rs:find_a_portrait_in_the_current_category"]
asks:
  - Which picker filters portraits by ResRef or row number?
  - How can two portraits share a name without a filter picking the wrong row?
  - Why keep a portrait selected after the search hides it?
fingerprint: v3-4e60ab7af63d9bbb.d2043eda7cbdb584.096df70e122c99e5.1de9d1297ee898cf
created: 2026-12-29
author: august
---
Each picker supplies the rows it already offers, including its picture and category checks. The shared search matches the portrait name with its po_ prefix or the exact table row number. Search within the offered list and cache by its identity and the typed text. Do not treat an index in the filtered grid as a PortraitId. A plot character can reuse the name of a creature portrait.

The grid requests images only for the visible rows and a small lookahead. Changing the search can hide the current selection. The wizard still uses the offered list for the current portrait, preview and page validity. In the search field, Down or Enter selects the first matching row and gives the keys to the grid. The modal writes the row on confirmation. Cancel leaves the document unchanged.

Find from a focused portrait grid belongs to that grid, including when the wizard also shows appearance search. Down and Enter from a blank field return to the grid with the current choice intact. The standard dialog rule applies to Escape. It clears a query, then cancels on the next press.
