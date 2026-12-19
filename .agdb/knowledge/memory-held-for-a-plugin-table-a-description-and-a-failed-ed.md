---
type: Gotcha
title: "Memory held for a plugin table, a description and a failed edit"
description: "Count the copies the host keeps even when Luau shares a string or retains just one method, and refuse the whole edit before changing a row."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T15:34:04Z }
touches: ["crates/mg-plugin/src/tables.rs:Grid", "crates/mg-plugin/src/runtime.rs:Charge", "crates/mg-2da/src/lib.rs:TwoDa", "crates/mg-module/src/table_desc.rs:Description", "crates/mg-tlk/src/lib.rs:Tlk"]
asks:
  - Why can a plugin hit the memory limit writing a 2DA it could read?
  - Where does a job charge copies of an aliased cell or a script list?
  - How do table methods keep their share of the plugin budget?
  - Can a failed add_row change the table or its charge?
fingerprint: v3-7e701cbb682eb7fb.1c994a53cad0e9c9.12b08b3f396271f0.def71b2db0d8ca27.9d863260cb036263.abba28794935ee27
created: 2026-12-19
author: august
---
Luau counts an interned string once. Rust may copy it into every cell of a row, every column definition, or every column that names the same list of script constants. Taking a Vec<String> as input would create every copy before the host could refuse the call. Read one LuaString at a time. Hold room for the cells, the lookup and each copy before making it. A borrowed game table pays for its own copy on the first successful edit.

A temporary Charge gives its bytes back on error. Validate the whole row and update the Luau metadata with raw_set before changing the host table. On success absorb the reservation. Keep the charge beside the data in the same Rc. A plugin can keep t.get or d.name after discarding the table, so dropping the outer table alone must not release anything. A program keeps its references through the job. A new reservation can collect unreachable objects before refusing.

The size of a file can badly underestimate what the job will hold. A short 2DA row pads to the column count. Several talk table entries can point to the same text. Aligning a 2DA repeats the width of the widest cell across every row. Count the actual shape on input. Compare with the original before reserving the widths of the output. A short aligned file with one long value may fit as written, even when padding all rows would take hundreds of megabytes. Charge the encoded copy with the text on a changed file. Reserve each wide row exactly on a column edit, and count spare lines in a growing talk table. Write cells directly into the output instead of building a second matrix of strings. This is an estimate of host data, not a bound on process memory, allocator overhead or parser scratch space. Keep the 512 MB setting separate from Luau's limit.
