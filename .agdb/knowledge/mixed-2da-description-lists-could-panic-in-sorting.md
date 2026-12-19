---
type: Gotcha
title: Mixed 2DA description lists could panic in sorting
description: How to order integer runs around text in a 2DA description and preserve a written value over script constants.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T15:07:51Z }
touches: ["crates/mg-module/src/table_desc.rs:Description", "crates/mg-module/src/table_desc.rs:constants_in"]
asks:
  - Why did a mixed list crash when I opened my 2DA?
  - How do list values sort when there are labels and fractions?
  - Which wins when a column defines a value with the same name as a script constant?
fingerprint: v3-dc35abd1e5423736.12b08b3f396271f0.141b87d44bd430ae
created: 2026-12-19
author: august
---
A list can contain text, fractions and integers. Comparing a text value equal to every number while comparing the numbers with each other gave Rust a contradictory order. The 21 entries in a_mixed_list_orders_whole_numbers_on_either_side_of_text reproduced a panic in the real description parser. Text and fractions stay in place. Sort the runs of whole numbers on either side separately, with names breaking ties. The editor and mg.twoda.describe share the parser.

A script's constants are already unique by name, including those from its includes. Ask the original TOML values map whether each name is already given. Rechecking the whole growing list for every constant made the cost quadratic. A written value still wins over a constant of the same name.
