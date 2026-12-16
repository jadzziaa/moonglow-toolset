---
type: Decision
title: NWScript engine types use Keyword colors while staying identifiers
description: Why the editor colors stock engine type names in the UI and how the live and whole-script display paths agree.
tags: []
status: stable
generated: { by: agdb/0.2.1, at: 2026-12-16T07:18:20Z }
touches: ["crates/mg-ui/src/script_view.rs:element", "crates/mg-ui/src/script_layout.rs:piece_job", "crates/mg-script/src/outline.rs:parse_type"]
asks:
  - Why is effect an identifier in the NWScript lexer?
  - Where do I change which NWScript types get the Keyword color?
  - Why does a wrapped script lose syntax coloring on part of a name?
fingerprint: v3-e7cc95b8d9f686b7.e839491453b52f83.3decd322ed28fd2b.180077ee00e4caa3
created: 2026-12-16
author: August
---
The stock nwscript.nss ENGINE_STRUCTURE_0 through _7 are effect, event, location, talent, itemproperty, sqlquery, cassowary and json. Outline parses these through its Ident branch. Adding them to lex::KEYWORDS would change parsing and completion.

script_view::element checks the complete identifier span against those case-sensitive names. The live editor uses that decision in fingerprint, line_job and piece_job. Classify before clipping to a row, since the wrap may split an identifier. Whole-source highlight feeds the read-only viewer, Options preview, Help, declaration tips and Print. The engine_types tests cover exact tokens, a custom palette, and editing a word that wraps.
