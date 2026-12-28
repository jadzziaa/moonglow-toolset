---
type: Research Note
title: 'nasher source trees: what nasher writes and reads'
description: How nasher lays out projects, writes GFF JSON in 1.2.3, and packs a module. Includes differences from older releases.
tags: [nasher, source-trees, gff-json]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-28T05:24:39Z }
sources:
  - id: nasher
    resource: https://github.com/squattingmonk/nasher/releases/tag/1.2.3
    title: nasher 1.2.3 and its change to float output
  - id: corpus
    resource: crates/mg-corpus-tests/tests/nasher.rs
    title: Direct comparison of nasher trees with Moonglow
  - id: precision
    resource: crates/mg-gff/src/json.rs, crates/mg-module/src/nasher/mod.rs, apps/mg/tests/merge_gff.rs
    title: JSON output, Double readback and mixed-version merges
verified:
  - { by: codex/gpt-6.3-astra, at: 2026-12-28T05:33:09Z }
---

# nasher source trees: what nasher writes and reads

The project layout and packing rules came from nasher 1.1.3 and
neverwinter.nim 2.3.1 (`src/nasher/utils/nwn.nim`, `unpack.nim`,
`utils/target.nim` and `gffjson.nim`). The reference for GFF JSON is
[nasher 1.2.3](https://github.com/squattingmonk/nasher/releases/tag/1.2.3).
The corpus tests compare its unpacked files directly with Moonglow's
output, then read and write each resource again. Set `NWN_TOOLS_BIN` to
the directory containing that release for exact comparisons. Older
versions exercise reading, saving and packing. The full corpus and runs
with `MOONGLOW_REQUIRE_CORPUS=1` require 1.2.3.[^corpus]

## A GFF resource's text

`nasher unpack` runs `nwn_gff -k json` on each GFF, then:

1. **Fields it drops:**
   - `module.ifo`: `Mod_ID`, which `nwn_gff` sometimes can't read back.
   - An area's `.are`: `Version`, which Aurora increments at every save.
2. **Keys are sorted** in every object, comparing them ignoring ASCII case.
   The sort is stable, so keys equal but for case keep the file's order.
   `__data_type` and `__struct_id` sort first, because `_` comes before the
   letters once lowercased.
3. **Floats are rounded** to `truncateFloats` places (default 4):
   - Each value is formatted with that many decimals, trailing zeros are
     trimmed, and the result is read back.
   - Under a key named `Bearing` or `Orientation`, a value that rounds to
     -π becomes +π.
   - Integers are left alone.
4. **The text is written** with Nim's `pretty()` and a final newline:
   - two spaces of indent and `"key": value`;
   - `{}` and `[]` when empty;
   - Nim's string escapes: `\n \b \f \t \r \" \\`, `\u000b` for vertical tab,
     and other control characters as `\u00XX` with uppercase hex. `/` and
     non-ASCII characters are written as they are, in UTF-8.
5. **Float spelling.** nasher 1.2.3 prints the shortest digits that
   read back to the rounded number. Whole numbers keep a decimal point
   unless written with an exponent. A number that rounds to zero becomes
   `0.0` from either direction. The 1.2.0 to 1.2.2 releases kept `-0.0`.
   The 1.1.3 release also used 16 significant digits, so it could write
   `95.97790000000001` for `95.9779`.[^nasher]

Moonglow reads a Double such as `15000000000000030.0` with exact decimal
rounding. The JSON merge driver ignores a change in the sign of zero
when comparing three JSON files. Binary GFF comparisons still use the
bits of each Float and Double. NWNT keeps its fixed decimal places.[^precision]

What `nwn_gff` puts into the JSON:
- **Field types:** each field is `{"type": ..., "value": ...}`.
- **Voids** are base64 in `value64`.
- **Localized strings** are `{"<language*2+gender>": text, "id": strref}`,
  without `id` when there is no strref.
- **Struct ids:** a struct field carries `__struct_id` beside `type`, and list
  items carry their own. A struct id of 0xFFFFFFFF is left out. Ids are
  printed as signed 32-bit numbers.
- **The file type** is in `__data_type`.
- **Text** is decoded from windows-1252, unless `nwn_gff --nwn-encoding`
  (passed through nasher's `gffFlags`) names another codepage.

## Other files

- **Scripts (`.nss`) and anything that isn't a GFF** are copied unchanged.
- **Compiled scripts (`.ncs`) are build output.** Unpack never writes them,
  and pack compiles them from the `.nss`.
- **TLKs** become JSON through `nwn_tlk` when the target is a `.tlk`.

## Where files go (`unpack`)

For each file in the archive:
- **Already in the tree:** if the target's source tree has a file for it
  (`name.ext`, or `name.ext.json` for a GFF), it is written there.
- **More than one place:** `onMultipleSources` decides (by default nasher
  asks).
- **New files:** the first `[rules]` pattern matching the file name decides
  its folder; a destination of `/dev/null` discards the file. Patterns are
  globs on the name alone (`"*" = "src"`). Without a match the file goes to
  `unknown/`.
- **Deleted resources:** with `--removeDeleted`, their source files are
  deleted.

## `nasher.cfg`

The format is Nim's parsecfg, not TOML: keys may repeat (`include` twice).
- **Sections:**
  - `[package]`, with `[package.sources]`, `[package.rules]` and
    `[package.variables]`;
  - then one or more `[target]` sections, each with its own `.sources`,
    `.rules` and `.variables`;
  - `[package]` must come first.
- **Keys:** a target takes `name`, `file`, `description`, `default`,
  `parent`, `group`, `flags`, `branch`, `modName`, `modMinGameVersion`, and
  `modDescription`. Sources take `include`, `exclude`, `filter` and
  `skipCompile`.
- **Unknown keys** in a `[target]` or `[package]` section are treated as
  unpack rules.
- **Inheritance:** a target inherits each missing field from its `parent`
  target, or from `[package]` if it has none. Lists (includes, rules and so
  on) are inherited whole, not merged. Variables are merged.
- **Variables** are written `$name` or `${name}`, looked up in the target's
  variables and then the environment.
  - `$target` is the target's name.
  - `$ext` is left as it is (in a rule's destination, it is the file's
    extension).
- **The default target** is the one with `default = true`, or the one named
  by `[package] default`, or else the first.
- **Source files:**
  - The `include` globs are walked from the package root, in order. Hidden
    files and directory links are skipped.
  - Files that the `exclude` globs also walk are removed, and duplicates are
    dropped.
- **Glob syntax:** `*` doesn't cross `/`, `**` spans folders, and `?`,
  `[...]` and `{a,b}` work as usual. Matching ignores case on Windows.
- **Per-user settings** live in `.nasher/user.cfg` (package) and
  `~/.config/nasher/user.cfg` (global): `gffFormat` (`json` or `nwnt`),
  `gffFlags`, `truncateFloats`, `removeUnusedAreas`, `onMultipleSources`,
  `installDir`.

## What Moonglow does differently

- **The area list:** on opening a project, Moonglow adds to `module.ifo`'s
  area list the areas the tree has but the list misses (after a merge, say),
  as nasher's pack would.
  - It keeps listed areas the tree lacks, which nasher's pack drops. They
    may be in a hak: Kingmaker, ShadowGuard and Witch's Wake keep all their
    areas in haks.
  - The change is counted as read, so `module.ifo.json` is rewritten only
    with other changes to it.
- **Conflicts:** a save never replaces or deletes a file that changed on
  disk since it was read. It writes nothing and names those files.
- **Settings:** Moonglow reads `gffFormat` for new resources. Existing
  GFF sources keep their [JSON or NWNT format](../manual/03-modules.md#nwnt-projects).

## In the engine

nasher's rounding is visible in the game. The shipped modules, packed from
their nasher trees, present the same areas and objects as the originals
(6,389 objects in eight modules, `engine_modules.rs`), but objects may sit
a hundredth of a meter away. They may also face a degree differently.
`GetFacing` reports whole degrees. In older files, a bearing of `-0.0`
can read as 360. A larger `truncateFloats` keeps more precision.

## Packing

- GFF JSON goes back through `nwn_gff`, and scripts are compiled, skipping
  `skipCompile`.
- `module.ifo`'s area list is then rebuilt from the `.are` files present, in
  file-system order, unless `removeUnusedAreas = false`. An area without a
  `.git` gets a warning.
- `modName`, `modDescription` and `modMinGameVersion` are applied.
- Files matching `filter` are left out, and `nwn_erf` packs the rest.

[^nasher]: Compare the 1.1.3, 1.2.2 and 1.2.3 releases using the same `nwn_gff` and `truncateFloats` settings.
[^corpus]: See `moonglow_writes_what_nasher_unpacks` and `projects_save_what_nasher_unpacks` in the formats group.
[^precision]: See `nasher_decimal_preserves_a_large_double` and `only_json_merges_ignore_the_sign_of_zero`.
