---
type: Manual Page
title: Command-line tools
description: The mg command-line tool - archives and files, the game's resources, modules, setting fields and edit files, several areas at once, the machine's locks (mg lock), JSON output, nasher projects and NWScript in other editors. Includes per-program permissions for external plugins.
tags: [manual, command-line, mg]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-21T11:54:19Z }
sources:
  - { id: plugin-list, resource: apps/mg/src/plugins.rs }
  - { id: server, resource: "crates/mg-serve/src/lib.rs, crates/mg-serve/src/window.rs, apps/mg/src/serve.rs" }
  - { id: gpu, resource: "apps/mg/src/lock.rs, crates/mg-lock/src/slots.rs, docs/locks.md" }
  - { id: conversation-merge, resource: "crates/mg-module/src/merge/align.rs, apps/mg/tests/merge_gff.rs" }
  - { id: lsp, resource: "apps/mg/src/lsp.rs, Server::scan and initialize" }
  - { id: editors, resource: "Linux editor checks with mg 5.32.0, Neovim 0.11.5 and 0.13.0, Helix 25.07.1, December 18, 2026" }
---

# Command-line tools

`mg` is Moonglow's command-line tool. It does from a terminal the work that
scripts and build pipelines need: archives, GFF files, the game's
resources, and building modules. Every Moonglow package includes it:

| Package | Running `mg` |
| --- | --- |
| AppImage | Make a link to the AppImage with the name `mg`. If you start the AppImage through this link, it runs `mg` and not the GUI: `ln -s ~/Applications/Moonglow-*.AppImage ~/.local/bin/mg` |
| Flatpak | Run `flatpak run --command=mg io.github.moonglow_toolset.Moonglow …` |
| Windows | Run `mg.exe` in the installation folder. For an installation for your user only, this folder is `%LOCALAPPDATA%\Programs\Moonglow Toolset`. |
| macOS | Run `/Applications/Moonglow Toolset.app/Contents/MacOS/mg` |

```text
mg [--root GAME] [--user-dir DIR | --no-user-dir] [--userpatch] [--workshop] [--no-aliases] [--json] COMMAND ...
```

These options apply to all commands:

- `--root` is the game's folder. By default, it is `$NWN_ROOT`. If that
  is not set, it is Steam's game folder.
- `--user-dir` is the user folder. By default, it is `$NWN_HOME`. If
  that is not set, it is the user folder of the platform.
- `--no-user-dir` reads the game alone.
- `--userpatch` reads the haks that the user folder's `userpatch.ini`
  names.
- `--workshop` reads the Steam Workshop items that you are subscribed to.
- `--userpatch` and `--workshop` read this content as the game does. They
  also read it as the Game Content switches of Options › Folders make the
  window read it. Both options are off unless you give them. See
  [Options](10-options.md#game-content).
- `--no-aliases` does not follow the folder aliases in the user folder's
  `nwn.ini`. The command then reads the user folder's own `hak/`, `tlk/`,
  and the other folders. The switch in Options › Folders does the same.
- `--json` prints the result as JSON (see below).

`mg COMMAND --help` describes each command.

## Archives and files

| Command | Does |
| --- | --- |
| `mg tileset-palette SET [-o OUT]` | Makes a tileset's palette (`<tileset>palstd.itp`) from its `.set` file. The palette holds the groups and the features (in a folder, a terrain), the terrains, and the crossers. |
| `mg ls ARCHIVE` | Lists a `.mod`, `.hak`, `.erf`, `.nwm`, or `.sav` file. For each resource, it shows the size and the name. With `--json`, the result has `resources`, each with `name` and `size`. `--sha256` adds the SHA-256 of each resource (`sha256`). To do this, the command reads the full archive. If the processor has SHA instructions, a 1.5 GB hak takes less than one second. If the processor does not have them, the same hak takes about three seconds. |
| `mg unpack ARCHIVE OUT` | Unpacks the archive into the folder `OUT`. |
| `mg pack DIR ARCHIVE` | Packs a folder into an archive. The extension sets the type of the archive. If an archive was already there, the new archive replaces it only when the new archive is complete. If the archive is in the folder that you pack, the command does not put the archive into itself, and a note tells you. The command warns you if files would start past 2 GiB, because the game stops reading there. `--compile-models` compiles the models kept as text (ASCII `.mdl`) as they go into the archive. It compiles each model against its supermodel, from the folder or from the game. If the supermodel comes from the game, the command needs the game, and it finds the game as the other commands do. A model goes into the archive as the text it is, and the command names it, in these cases: the model does not compile, the model has errors that `mg verify` would name, or its supermodel is not found. |
| `mg model compile IN.mdl OUT.mdl` | Compiles one model kept as text into the binary model that the game loads. The result is the same as what the game's own compiler makes. The command looks for the model's supermodel beside the model first, then in the game. The model's nodes take their part numbers from the supermodel. The command looks for the materials (`.mtr`) that the meshes name in the same way. The command prints the compiler's notes, by line: what the compiler left out or made up. One of these notes is a node with no `parent` line. The game leaves such a node out of the model, together with the nodes under it. |
| `mg model decompile IN.mdl OUT.mdl` | Writes a binary model as the text that it compiles from. `mg cat --text` does the same for a game resource. A body part's skin can be compiled against the skeleton of the creature that wears it (Beamdog's HD bodies). In that case, the command names the bones from that skeleton (`pmh0` for `pmh0_neck001`). It finds the skeleton beside the model or in the game. If the skeleton is not found, the bones stay unnamed, and the text says so. |
| `mg model info MODEL` | Shows a model's facts. The model comes from its file (text or compiled), or by its name from the load order (`plc_a01`). `--module` and `--hak` work as for `mg cat`. The facts are these. Its classification: `effect`, `tile`, `character`, `door`, or `other`. `other` is the byte 0. A text gives the byte 0 if it has no `classification` line, or if it has a word that the game does not know, for example `gui` and `item`. Its nodes, by kind. Its faces: `faces` is the triangles of every mesh, and `faces_rendered` is the triangles of the meshes that the game draws (`render` on, and not the `aabb` of a walkmesh). Its vertices. The command counts the faces and vertices as the game's compiler makes them from a text. If a face has two corners on one vertex after the vertices are merged, the command leaves that face out, as the game leaves it out. The command counts such faces in `faces_left_out`. This value is 0 for a compiled model. If the reader passed over something in a text, for example faces past its vertices, the command says it with its line (`notes` with `--json`). The box that its drawn meshes fill: `bounds`, with `min` and `max` in the model's space at rest. Each node is placed by the positions, orientations, and scales of its parents. A skin is at its bind pose, as its vertices lie. The box leaves out the particles of emitters, lights, walkmeshes, and meshes that are not drawn. `bounds` is `null` for a model that draws no mesh. Its skins, with the bones that their weights move and their triangles: `skins`, each with `node`, `bones`, and `faces`. The top-level `bones` holds the bones of all the skins, each one once. The textures that it names: those of its meshes, emitters, and flares. The materials. Its supermodel (`null` for none). Its own animations, each with `length`, `transtime`, and the number of `events`. The command does not list the animations that its supermodel gives it. `--json` is for scripts. The facts are the same for a model's text and for the model compiled from it, except `faces_left_out` and the notes. |
| `mg texture convert TEXTURE… (-o FILE \| --to FOLDER)` | Converts textures between TGA, PNG, and DDS. A texture is a file (`.dds`, `.tga`, `.png`) or a name in the load order. `c_wolf.tga` is that file. `c_wolf` is the one that the game draws: the game takes a DDS over a TGA, but the TGA of a texture whose TXI has the rippling procedure (`proceduretype arturo`, not shiny water). `--module` and `--hak` work as for `mg cat`. `--list FILE` gives more textures. `-o FILE` writes one texture, and its extension sets its type. `--to FOLDER` writes many textures, each by its name, as `--as dds` (the default), `tga`, or `png`. A DDS is written in BioWare's format, as the game's own are. `--standard` writes the `DDS ` header that other programs read. The game reads both. A DDS is in DXT5 if any texel is less than opaque, and in DXT1 if no texel is. `--format dxt1` or `dxt5` chooses the format. If you ask for DXT1 for a picture with alpha, the alpha is kept in one bit, which the game draws black. A DDS has every mip level down to 1×1. `--no-mipmaps` writes the largest level alone. The client reads past it, which gives noise at a distance. If a DDS stays in its format and size, the command copies it and does not encode it again, and it makes the levels that it does not have. The command reads a DXT1 in BioWare's header as opaque, as its header says and as the game draws it (its one-bit texels black). A standard DXT1 keeps its bit (the cut-outs of NWN2). The command only copies ATI1 and ATI2 (one or two channels: normal and height maps), into a standard DDS at their own size. `--pow2` makes each side the nearest power of two. `--max-size N` makes the larger side N or less, and keeps the shape. With `--pow2`, it halves both sides until the texture fits. `--bleed` fills the color of hidden texels (alpha 0) from the visible texels around them. `--bleed=ALPHA` does this for texels under ALPHA. Then filtering and mip levels do not bring what was under a cut-out into its edge. Rows keep the game's order: the command turns a PNG over as it reads it and as it writes it, so the PNG shows the right way up. With `--json`, the result has `files`, each with: `input`; `from` (the file, or the layer it was read from); `output`; `type`; `container` (`bioware`, `standard`; `null` for TGA and PNG); `format` (`dxt1`, `dxt5`, `rgb8`, `rgba8`…); `width`; `height`; `mips`; `has_alpha` (any texel written less than opaque); `reencoded`; `size`; and `source` (the input's `type`, `format`, size, and `mips`). It also has `failed`, each with `input` and `error`. The command writes over files that are already there only with `--force`. It refuses two textures to one file, before it writes anything. `--dry-run` writes nothing. If a texture cannot be read or converted, the run fails after the command writes the others. |
| `mg texture info TEXTURE…` | Shows the facts of each texture, as many as you give. A texture is a file or a name in the load order, as `mg texture convert` takes them. `--list FILE` gives more. The facts are: its size; its type (`dds`, `tga`, `png`, `plt`); the header of a DDS (`container`: `bioware`, `standard`) and the alpha mean in BioWare's header; the format (`dxt1`, `dxt5`…, `rgb8`, `rgba8`, `gray8`; for a PNG, its color type and depth, `rgba8`, `graya16`…); the mip levels; whether the format holds alpha (`has_alpha`); how the texels of the largest level use alpha (`alpha`: `opaque`; `binary`, for only clear and opaque, as a cut-out; `blended`); the layers that a PLT uses (`layers`: `skin`, `hair`, `metal1`… `tattoo2`); and the file's `size`. `--headers` does not read the alpha of the texels (`alpha` is null). A PNG is then not unpacked. If a texture cannot be read, the command says so (`failed` in `--json`), and the run fails. The 4,938 textures of the game's creatures and trees take about one second. |
| `mg texture plt-split PLT… --to FOLDER` | Splits PLTs into two grayscale PNGs each, for scripts and paint programs. A PLT is a file or a name in the load order (`pmh0_chest001`). `NAME.shade.png` holds the shade of each texel: the column of its layer's palette that it is drawn with. `NAME.layers.png` holds the layer of each texel as its value: 0 skin, 1 hair, 2 and 3 metal, 4 and 5 cloth, 6 and 7 leather, 8 and 9 tattoo. Both PNGs are the right way up. With `--json`, the result has `files`, each with `shades`, `layers`, the size, and `layers_used`. `--force` and `--dry-run` work as for `mg texture convert`. |
| `mg texture plt-join SHADES.png LAYERS.png -o OUT.plt` | Joins the two PNGs back into a PLT. The result has the same bytes as the PLT that they were split from. The header has a word that nwn.wiki calls unused, which is 10 in most of the game's files. The layers PNG keeps this word in its text. Both PNGs must be one size, every texel must be gray, and each layer must be 0 to 9. If not, the command writes nothing. The command writes over a file that is already there only with `--force`. |
| `mg gff INPUT [-o OUTPUT] [--module PATH] [--names]` | Converts a GFF file to JSON, or JSON back to GFF. The JSON is the format of neverwinter.nim and nasher, written as `nwn_gff -p` writes it. This includes its notation of floats (`0.0000002499999993688107`, not `2.499999993688107e-7`), its string escapes, and the fields in the file's order. The text is in Windows-1252, or by the `encoding.2da` table of the module that you give (in its haks). `--names` names what the number of a field stands for, as the raw fields view does ([The main window](02-main-window.md)). It reads these names from the game's 2DAs. Examples: `"row": "Human"` beside the `"value"` of a race; an item property's subtype and value, by the tables that its other fields name; the animation of a conversation line; a talk-table string; a faction, by the module's own factions (with `--module`); and `"__row"` on each skill of a creature and each page of a store. JSON with these names reads back the same as JSON without them. |

## The game's resources

| Command | Does |
| --- | --- |
| `mg which NAME.EXT` | Shows where a resource comes from in the game's load order. It gives the layer that the game reads the resource from. Then it gives each layer whose copy that one overrides ("hak:low (overridden by hak:top)"). `--module MODULE` also puts the module's haks and the module in the load order. `--hak PATH` adds your own ([below](#haks-and-folders-of-your-own)). |
| `mg cat NAME.EXT` | Prints a resource to standard output. `--text` prints a compiled model (`.mdl`) as the text that it compiles from. `--module` and `--hak` work as for `mg which`. |
| `mg cat NAME.EXT… --to FOLDER` | Writes many resources into a folder in one run. It writes each resource by its name, from where the game reads it. It opens every archive once, so thousands of resources take one or two seconds. One run of `mg` for each resource takes about a tenth of a second each. `--list FILE` gives more names, one on each line. `-` is standard input. The command passes over blank lines and lines that begin with `#`. It takes each name once. The command prints each resource with its layer, size, and SHA-256. With `--json`, the result has `resources`, each with `resource`, `found`, `layer`, `file`, `size`, and `sha256`, or with `found: false` and `why`. It also has `missing`. If a name is found nowhere, or is not the name of a resource, the command says so. The run then fails after the command writes the others. `--dry-run` says the same and writes nothing. The command writes over files of those names in the folder only with `--force`. `--text` writes compiled models as text. |
| `mg layers` | Shows the layers of the load order and their sizes. |
| `mg tlk STRREF…` | Shows talk-table strings by number. |
| `mg tlk-export TABLE.tlk OUT [--module MODULE]` | Writes a talk table as JSON (as neverwinter.nim's `nwn_tlk` writes it) or as CSV. The extension of `OUT` (`.json`, `.csv`) sets the format. If `TABLEf.tlk` is beside the table, the CSV also has the text of this feminine table. The JSON holds one table, as the JSON of `nwn_tlk` does. To get the feminine table, export `TABLEf.tlk` separately. The StrRefs in a CSV are those of a custom table, as a module's files name its lines (16777216 and up: line 131 is 16777347). `--base` numbers the lines from 0, as the lines of the game's own `dialog.tlk` are named. `--module` reads the text by the module's `encoding.2da` (in its haks), if the module has one. A sound length can be no number (infinite), in a damaged table or in a table from another tool. The JSON then has `"soundLen":"inf"`, as `nwn_tlk` writes it, and the CSV has `inf`. `mg tlk-import` reads both formats. |
| `mg tlk-import TABLE.tlk FILE [--language CODE] [--module MODULE]` | Reads a `.json` or `.csv` file of lines into a talk table and saves it. If the table is not there, the command makes it. The command sets the lines that the file has. The other lines stay as they are. `--dry-run` says what would change. If no line of the table changes, the command does not write it again. With `--json`, `saved` says whether it wrote the table. A table that the command makes is in the `--language` language (`en`, `fr`, `de`, `it`, `es`, `pl`). Without `--language`, it is in the JSON's own `language`, and without that, in English. Its text is written in the codepage of that language (Windows-1250 for Polish). `--module` writes the text by the module's `encoding.2da` (in its haks), if the module has one. |
| `mg 2da-check FOLDER` | Holds your own tables to their descriptions. It checks every `name.2da` under the folder that has a `name.2da.toml` beside it. A description can say a number's range, a list or flags (which can come from a script's constants), a row of another table, or a cell that must be filled ([what a description says](03-modules.md#a-tables-description)). The command prints each wrong cell with its row and the reason. If any cell is wrong, the command fails, so a build can run it. `mg 2da-check TABLE.2da` checks one table. It uses the table's own description, or its family's. For a `spells.2da` or `baseitems.2da` of yours with no description, it uses Moonglow's description of the game's table. The command finds the scripts and tables that a description names in the folder, or else in the game. For one table, it looks in its repository or nasher project, or in `--beside FOLDER`. The custom strings (16777216 and on) of a `strref` column are held to the talk table that `--tlk FILE` names (a `.tlk`, or a nasher project's `.tlk.json`). If `--tlk` is not given, they are held to the folder's own talk table, if it has one. If neither is there, the command does not look them up, and it says so. A game installation is not necessary. |
| `mg 2da-set TABLE.2da COLUMN=VALUE… (--row N \| --where COLUMN=VALUE \| --append)` | Sets cells of a 2DA file and saves it as it is laid out, as the 2DA editor saves it. The layout includes whether its columns are in line, their widths, the labels of its rows, tabs, and line ends. The command sets the cells in one of these rows. `--row N` is the row of that number. `--where` is the one row whose column has that value (`--where Label=Sword`). If no row or several rows match, that is an error, and the error names them. `--append` adds a row at the end, numbered after the last, with its other cells empty. The command writes a value with a space in quotes. `COLUMN=` or `COLUMN=****` empties a cell. The command refuses a column that the table does not have, a row that it does not have, or a value that a cell cannot hold (a double quote, a line break). It then writes nothing. `-o FILE` writes the table to that file, and not to `TABLE.2da`. `--dry-run` says what would change. With `--json`, the result has `row`, `appended`, `cells` (each with `column`, `from`, and `to`), and `written`. |
| `mg 2da-diff A.2da B.2da` | Shows what is different between two tables, by row number and column name. It does not compare layout, case, or column order. It shows the columns and rows added and removed, and each cell that is different. `--edits FILE` writes an edit file for `mg apply` that sets the table in a module to B. |
| `mg 2da-diff A.2da B.2da --base BASE.2da -o MERGED.2da` | Merges two tables that were both made from BASE. The command takes what either table changed. If both tables changed a cell, each to a different value, that is a conflict. Two rows added under one number are a conflict too, if they are different. On a conflict, the command fails and writes nothing, unless `--prefer a` or `--prefer b` says which table to take. `--edits FILE` writes the merged table as an edit file. |
| `mg tlk-diff A.tlk B.tlk [--base BASE.tlk -o MERGED.tlk]` | Does the same for talk tables, by line. `--lines FILE.json` writes the lines that are different as a file for `mg tlk-import`. |
| `mg tlk-alloc TABLE.tlk --from NAMES.toml` | Writes a custom talk table from strings kept by name. See [Strings by name](#strings-by-name). |

### Haks and folders of your own

`mg which`, `mg cat`, and `mg model-files` take `--hak PATH` as often as
necessary. `--hak PATH` adds one of these to the load order:

- a hak, ERF, or module (`.hak`, `.erf`, `.mod`);
- a folder of loose files. Only the files in the folder are read, not the
  files in its folders.

The first one that you give wins over the next. All of them win over
every hak: the game's haks, the user folder's haks, and the haks of a
`--module`. They are under the portraits folders and the user folder's
`development/`. `--no-user-dir` leaves out the user folder's folders. The
command names the layer by its kind and the path as you gave it:
`hak:build/hak/top.hak`, `folder:assets/models`.

## Modules

| Command | Does |
| --- | --- |
| `mg info MODULE` | Shows the module's name, tag, entry area, areas, haks, talk table, game version, and resources by type. The areas are those that its area list names, which are the areas that the game loads. The command warns of an ARE that the list leaves out (`unlisted_areas` in the JSON). |
| `mg find MODULE` | Finds blueprints and objects placed in the areas. These options narrow the search, each as often as necessary. `--type utc,utp`. `--tag`, where `*` matches any run of characters. `--name`: words that the name contains, in the name as the module tree shows it. That is the talk table's string if the object has no name of its own, and the name in another language if it has no English name. `--resref`: the blueprint of a placed object. `--area`. `--placed` or `--blueprints`. `--where Label=Value`: the value of a field, with `*` as in tags. `Label` alone finds what has the field. A field that holds a row of one of the game's tables also takes the label or name of the row, for each type that it is a row of (`--where Race=Human`). `Appearance=Chest` is a placeables.2da row for a placeable, and a doortypes.2da row for a door. If two rows have that name, the command says so, and you must give the row by number or label. `--palette-group GROUPING/GROUP` lists a group of a [palette grouping](03-modules.md#palette-groupings) instead (`Kind/Tables`, by the grouping's id or title). `Kind/Other` lists the blueprints of no group. The built-in [Source](05-blueprints.md#where-a-blueprint-comes-from-source) grouping is in every project: `Source:Game`, `Source:Haks`, `Source:Module`, and `Source:Override` (a colon or a slash). Each blueprint in the JSON has its `source`. You can give `--palette-group` more than once, as the palette's [Filter](05-blueprints.md#only-some-groups-filter) chooses groups: two groups of one grouping list the blueprints of both (`--palette-group Kind/Tables --palette-group Kind/Seats`), and groups of two groupings list the blueprints that are in both (`--palette-group Kind/Tables --palette-group Property/Large`). The JSON's `groups` names each group given. The command lists the blueprints of the standard palettes (the game's and the haks') and of the module's custom palettes that it is offered in. If the module has no custom palette file, the command uses the one that Build's Palettes would make, as the palette shows. Each blueprint comes with its palette, Tag, name, and category. `--type`, `--name`, and `--resref` narrow this list. |
| `mg search MODULE` | Finds blueprints, placed objects (and the items that they hold), areas, and conversations by what they hold. Each condition that you give must be met. If you give several conditions, all of them must be met: `--class fighter --feat "weapon focus (longsword)"`. With `--any`, one of them is enough. `--not` before a condition leaves out what meets it: `--class fighter --not --feat alertness`. It also leaves out what holds it, or is held by it. The conditions are these. `--var NAME`, where `*` matches any run of characters (with `--var-type int` and `--value`). `--property TYPE` (with `--subtype`, `--value`, `--param`). `--class` (with `--levels N` or `MIN..MAX`). `--feat`. `--spell` (with `--spell-class CLASS`: known or memorized as that class). `--skill` (with `--min-rank N`). `--appearance ROW` (with `--of creature`, `placeable`, `door`, `generic-door`, `waypoint`, or `item`). `--script NAME`. Any field, by `--field LABEL` with `--int N`, `--number RANGE` (`5..10`, `0.5..`, a float), or `--text TEXT`. With `--regex`, the names and texts are regular expressions: `--var '^tdod_(rent|own)' --regex`. A row is its number, or its name in the game's 2DAs and talk table (and in those of the module's haks): `--property "skill bonus" --subtype hide`. `--type uti,utc` and `--placed` or `--blueprints` narrow the search as in `mg find`. If the command finds an item blueprint, it also finds the item in the inventories of the blueprints that carry it. `--haks-and-game` also searches the blueprints of the haks and of the game that the module does not have, read-only. Each of these lines ends with the layer that the blueprint is read from (`key:nwn_base (read-only)`; `"layer"` in JSON). |
| `mg verify MODULE [--unused]` | Finds missing resources and problems in the custom content. With `--unused`, it also finds unused resources. It lists a script once: `unused\tx.nss\tsource and compiled`, `compiled only (no source)`, or `source only (not compiled)`. What counts as used is the same as for Build Module's [Unused](09-build-and-test.md#what-counts-as-used). If there are errors, the command fails, so a build pipeline stops. The command first compiles a project's scripts, in memory, as [Verify Module](09-build-and-test.md#verify-module) compiles them. |
| `mg roundtrip MODULE [--keep COPY.mod]` | Checks that Moonglow keeps the module as it is. The command saves a copy, which is a temporary copy. It does not touch the module. It reads the copy back and compares every resource byte for byte. Then it writes every GFF and 2DA again and compares what it reads back: the same fields and cells, which includes the fields that it has no name for. It lists what is different, and it fails if anything is different. **Build › Round-Trip Check** does the same in the window. |
| `mg model-files WHAT FOLDER [--module MODULE] [--hak PATH…] [--all] [--force] [--dry-run]` | Writes into a folder the files that the game draws one of these with: a model (`plc_a08`); a blueprint (`chest.utp`; also `.utd`, `.uti`, `.utc`, and a waypoint's `.utw`, for its flag); or an area (`tavern.are`). The files are models, walkmeshes, textures, and materials. They come from the module's haks, from the haks and folders that `--hak` gives ([as for `mg cat`](#haks-and-folders-of-your-own); a module is not necessary), and from wherever else they are. The command gives each file with the layer that it came from (`from` in `--json`). A blueprint comes with itself and with its row of the table that its look is chosen by (`placeables.2da-row-312.txt`). An area comes with its `.are`, `.git`, tileset, tiles, skybox, and the models of what is placed in it. The command leaves out the game's own files, unless all of the files are the game's, or you give `--all`. It does not write over files already in the folder without `--force`. If something that you name is found nowhere, the command says so (`missing` in `--json`). |
| `mg vars MODULE [NAME]` | Shows the variables that the project describes (`variables.toml`, see [Modules](03-modules.md#described-variables)). For each one, it shows its type, what it goes on, its values, and its help. For the values, it reads a script's constants and a table's rows. `--on KIND` shows those that go on one kind of object (`placeable`, `area`, `module`…). It never shows one that only the scripts set (`runtime`). `--undescribed` shows, in their place, the module's variables that no description names. It shows those on `KIND`, and of the names that the glob `NAME` takes. For each one, it shows its types, what it is on, where, and the description that it is near: one in another case, or a typo of a name that `undescribed` takes. This is available since Moonglow 2.13.0. With `--json`, the command gives these variables in `not_described`. With `--json`, each described variable also has its `default` and its field keys: `bool`, `form`, `label`, `tag`, and `resref`. |
| `mg claims PROJECT [list\|claim\|release\|hand\|merged] [AREA…]` | Works with the project's [claims table](03-modules.md#claimed-areas) (`[claims] file` in its `moonglow.toml`). `list` shows every area of the table and of the module, and whose each area is (`--json` too). `claim` and `release` mark the areas that you name as claimed or released by your builder code, as Claim This Area and Release Claim do. `hand` hands them to another builder (`hand --to CODE`), as the Claims Table's Hand To… does. With `--force`, the command acts on another builder's claim. `merged` marks the areas as merged, with their Tags as the module has them. The command writes the table, which is a file of the checkout: commit it. |
| `mg used MODULE [--add NAME] [--remove NAME] [--kind KIND]` | Works with what Unused counts as used, though nothing in the module names it. This is the `[used]` table of the project file. Beside a `.mod`, the project file is `NAME.moonglow.toml`, and the command makes it if there is none. The command lists the names. `--add` and `--remove` add or take out names or globs (repeatable). `--kind` is `scripts` (the default), `conversations`, or `blueprints`. An example is a script that `ExecuteScript` runs by a name that is made as the script runs ([What counts as used](09-build-and-test.md#what-counts-as-used)). |
| `mg builder-code PROJECT [CODE]` | Shows, sets, or (with `--clear`) takes out your builder code in a module folder or nasher project. The code is kept in the project's `.moonglow/user.toml`, which version control leaves out. The ResRefs that the window proposes begin with your code. The command also shows what the team's `[resrefs] pattern` makes of a name. If the pattern has no `{code}`, that is its own prefix, without a code. If you set a code that holds claims in the project's claims table, the command says so ([Modules](03-modules.md#your-builder-code)). |
| `mg checks` | Lists the checks that `mg verify` makes of custom content. For each check, it shows its id (a finding's `check` in the JSON), its group, and what it holds to be true. |
| `mg verify MODULE --skip WHAT` | Leaves something out of the check. The option is repeatable, or you can give several things separated by commas: `--skip tilesets,models,2das`. You can leave out: a group (`references`, which is missing resources; `tilesets`, `models`, `2das`, `objects`, `module`, or `plugins`); one check by its id (`set-hole`, as `mg checks` lists them, or a plugin's check as its findings name it); a category of missing references (`references:creatures`, the categories of Build Module's Missing Resources); the references that only the player's own content has (`references:override`, `references:userpatch`, `references:workshop`, or all three: `references:local`); a hak (`hak:NAME` or `NAME.hak`), or the haks that a glob matches on their name (`hak:cep2*`, `hak:cep2_{core,tex}`, `cep2*.hak`); `override`; `development`; one resource (`ttr01.set`, a tileset with the models of its tiles; `appearance.2da`; a model); or the resources that a glob matches on their whole name, with case not important (`ashto_*.mdl`, `[tz]cn01.set`, `c_horse_pack?.mdl`, `{helm,ashto}_*.mdl`: [the rule](09-build-and-test.md#verify-module), which is the rule of `[used]`). A comma inside `{a,b}` does not separate words. The command refuses a glob in a group, a check, or a category, and a glob that it cannot read. It adds the project file's `[verify] skip`. The command does not check what you leave out. The tilesets and models of a hundred haks take most of the time of a Verify. The JSON's `skipped` has an object for each word: `from` (`project`, `--skip`, or both) and, for a resource or a glob, `matched` (the resources that it left out, or the haks that a glob of haks left out, as `hak:NAME`). The text output gives the same as `left out` lines. A word that leaves nothing out gives a warning (on stderr, or in the JSON's `notes`). A word of the project file that Verify cannot read gives a warning there too. Only the rest count toward a failure. |
| `mg verify MODULE --timings` | Also prints how long each part of the check took, to stderr. The report does not change. The parts are: opening the module; the haks; the checks of each group; the time of the tilesets, 2DAs, materials, and models, each added up, with the longest of each; and the time of each check of the module's areas, objects, and blueprints, added up. Each of those files is read once, on every core, for all of these checks. |
| `mg verify MODULE --plugins DIR` | Also runs the checks of the plugins in `DIR`. `DIR` is a plugin's folder, or a folder of plugins. Their problems count with the others. A project's own plugins (its `plugins/`) run as you allowed them in Moonglow. For each plugin that did not run, a note says so. |
| `mg verify MODULE --allow-project-plugins` | Runs all the project's script checks, even if you have not allowed those scripts. Each external program still needs its own permission. This is for a build pipeline, where nobody is asked ([A project's own plugins](15-plugins.md#a-projects-own-plugins)). |
| `mg verify MODULE --fix CHECK` | Makes the fixes that the findings of a check offer, and saves. The option is repeatable. You give a check's id, as a finding's `check` says: `tag-unique`, `area-variables`, `var-runtime`, `static-transform`, `example.tag-conventions/tag-case`. The command makes each fix as Verify Module's button makes it. If an earlier fix changed what a fix would change, the command refuses that fix and names it. An earlier fix that takes items out is followed: two variables of one object both go. The report is of the module as the command found it, with a `fixed` line for each fix. Only errors that are not fixed make the command fail. `--dry-run` says which fixes the command would make, and changes nothing. Without `--fix`, the command changes nothing. A check that does not exist (mistyped, or a plugin's check that `--plugins` does not name) is an error, not "nothing to fix". If a plugin's fix asks something (it runs a command), the command says so and does not make that fix. |
| `mg plugin list DIR…` | Lists the plugins in the folders with their commands, checks, events, exporters, importers, wizards, panels, [material previews](17-plugin-api.md#material-previews), and settings. For a plugin with a preview, the JSON `preview` object gives its `id` and object `kinds`. Each command includes its submenus, as in `Make › Crafting › Workbench`. Each setting has a kind, scope, and value. `--project PROJECT` adds the project's own plugins. Each one comes with what you answered (`allowed`, `not asked`, `changed since allowed`, `denied`), its digest, and the values of its settings in the project. For an external program the list includes its interpreter and file digest. The JSON `program` object gives `file`, `interpreter`, `description`, `digest`, and, for a folder you named, `allow_with`. |
| `mg plugin allow PROJECT [ID…]` | Allows the project's script plugins as they are now. Without ids, it allows all its script plugins. External programs need a separate answer. Moonglow asks the same question when the project is opened. `--deny` keeps the plugins off. Moonglow keeps the answer in its own folder (`project-plugins.toml`), never in the project. It keeps the answer by the project's place on disk, the plugin, and a digest of the plugin's files. If a plugin changes, Moonglow asks about it again. A yes holds for the same files wherever the project is (moved or copied). |
| `mg plugin allow PROJECT ID --external` | Allows one [external program](15-plugins.md#external-programs) with your own rights. Add `--deny` to withdraw permission. The answer in `external-programs.toml` is for this project, id, set of files and interpreter. |
| `--allow-external ID=sha256:DIGEST` | Allows one program from a folder you named for this run of `mg plugin run`, `mg plugin test`, `mg verify`, `mg set`, `mg apply` or `mg bake-walkmesh`. Repeat for more programs. Check the files first. Copy the option from `mg plugin list DIR`. The digest covers the files, excluding the interpreter found on your PATH. The program runs with your rights. Neither `--yes` nor `--allow-project-plugins` gives that permission. |
| `mg plugin allow --prune` | Takes out answers for scripts and external programs kept for projects that are no longer on disk, for example a checkout or worktree that was removed. The command lists each one. It does this only when you ask, never on its own. A project on a drive that is not mounted is not on disk either, so mount the drive first. A script can lose approval in another project that uses the same files. Each program has its own answer per project. Installed programs keep their answers. Moonglow asks again about a project that ran on it. |
| `mg plugin check DIR…` | Reads each manifest. For a script, checks that the code loads within 5 seconds and registers what the manifest declares. A file can be an archive of one or more plugins. The command checks the archive as the installer does and checks each plugin inside it. The command also reads the test files of a folder (`tests/*.toml`), but does not run them. It finds a test file that does not read, a test of something that the manifest does not have, and a fixture that is not there. For a program the check reads its files without starting it. |
| `mg plugin test PLUGIN` | Runs a plugin's own tests. PLUGIN is a plugin's folder, or a folder of plugins. For a folder of plugins, the command runs the tests of each plugin that has tests, with its lines under its id. The tests are `tests/*.toml` in the plugin's folder: a fixture module, and what the plugin's checks, commands, and events must make of it ([Writing plugins](16-writing-plugins.md#a-plugins-own-tests)). The command prints one line for each test: `ok`, or `FAIL` with what was not as wanted. It prints a `note` under a test that passed without a game resource that it read. Then it prints a summary. The command fails if a test fails, or if there are no tests. `--module FIXTURE` runs every test on another module. The command never writes the fixture. A test reads the game's data from the game that `mg` finds (`--root`), or from the game at the test's own `root`. With `root = false`, it reads no game. Over either, it reads its own folder of game resources (`game/` beside the test file). Without a game, that folder is all that it reads. A test can run one of Moonglow's own checks on its fixture (`builtin = "tag-unique"`), by the fixture's project file. |
| `mg plugin run MODULE PLUGIN COMMAND` | Runs a plugin's command on a module and saves. The command makes the plugin's edits as one command, all or none. `--answer ID=VALUE` fills a field of a form. The other fields take their defaults. `--file PATH` is the file or folder that the plugin gets where it asks for one, in the order that it asks. `--yes` agrees where the plugin asks, and agrees to the haks that it writes. The plugin writes haks into `--hak-dir DIR`, or else into the user folder's `hak`. `--dry-run` prints the edits (a file that `mg apply` reads) and changes nothing. With `--event`, COMMAND is the id of something that the plugin does by itself. The command runs it as the window would run it at that time ([its events](17-plugin-api.md#ctxevent)). `--changed NAME` names a resource that the save changed or writes, or that was made. You can give it as often as necessary. If you name none, all of the module's resources are named. `--was MODULE` is the module as it was before a save. Its resources are the old ones, and the resources that are different are what the save writes. `--select` names the objects placed or pasted, and `--by` names what made them. What a `resource-saving` handler says goes in the notes (and in the JSON's `said`). A refusal makes the run fail. The plugin's settings are what the module's project files hold, or else the defaults. `--setting ID=VALUE` gives one setting for the run. What the plugin sets (`ctx.settings:set`) is kept in the project's files. A setting of scope `user` is kept where Moonglow keeps those settings: its own folder's `plugin-settings.json`, which it shares with the window. A run reads that file too. With `--dry-run`, the command says what the plugin sets and does not keep it. |
| `mg plugin export MODULE PLUGIN ID OUT` | Runs a plugin's exporter (plugin API 0.6), as File › Export does. The exporter writes the file OUT. An exporter to a folder writes into the folder OUT, which the command makes if it is not there. The module does not change. `--select` names what the exporter exports. An exporter for what is selected warns without it. `--answer`, `--answers`, `--setting`, and `--file` work as for `mg plugin run`. `--dry-run` writes nothing. The JSON's `files` are the files written. |
| `mg plugin import MODULE PLUGIN ID SOURCE` | Runs a plugin's importer (plugin API 0.6), as File › Import does. The importer reads SOURCE, which is a file of the kinds that its manifest names, or a folder. The command refuses a file of another kind. The command saves the importer's edits as one command, all or none. The options of `mg plugin run` apply: `--yes` and `--hak-dir` for a hak that the importer writes, and `--dry-run`. |
| `mg plugin wizard MODULE PLUGIN ID` | Runs a plugin's wizard (plugin API 0.6). The command answers each page from `--answers FILE` and from `--answer ID=VALUE` over it. `--answers FILE` is a JSON object of the fields' values by id (`{ "name": "Smithy" }`). The other fields take their defaults. The command goes on from each page to the next. It saves the edits of the wizard's Finish as one command. If the check of a page objects, that is an error. The command then says what the check said, and saves nothing. `mg plugin run` takes `--answers` too. |
| `mg plugin tidy PROJECT [PLUGIN…]` | Tidies what is kept of plugins' settings, as Tidy Up on the settings' form does. It works on the project's own plugins and on the plugins that you name. It takes out a value that is not of its setting's kind, or that is of no setting. The default is then used, as it was before. It moves a value that is in the other file than the file of its scope into the file of its scope. It works in the project's files and in Moonglow's own file (scope `user`). It leaves the table of another plugin alone, and says so. `--dry-run` says what it would do. |
| `mg plugin pack PLUGIN` | Packs a plugin's folder into an archive to give to other people (`ID-VERSION.zip`, or `-o FILE`). The command checks the plugin first. It leaves out hidden files and the plugin's `tests` folder. |
| `mg plugin install FILE FOLDER` | Installs a plugin from its archive into a folder of plugins, as Plugins › Install Plugin from File does. The command checks the archive, and no part of it runs. `--replace` installs over the same plugin that was installed from an archive before. An archive of several plugins installs each plugin into its own folder. It installs all of them or none: if one is installed already and you do not give `--replace`, it installs none. Its JSON is `{ "plugins": [...] }`. |
| `mg plugin remove ID FOLDER` | Removes a plugin that was installed from an archive from a folder of plugins, by its id. The command leaves alone a plugin that was put there by hand. |
| `mg nui new MODULE NAME` | Adds a NUI window to the module and saves. It adds the window's layout (`NAME.jui`, a window with a Close button) and what the [NUI Creator](18-nui-creator.md) keeps about the window (`NAME.txt`). NAME is 1 to 14 lower-case letters, digits, or underscores, because the scripts add `_o` and `_e`. The command refuses a name whose resources the module has. `--dry-run` lists the resources and adds none. In a nasher project whose sources leave out `.jui` and `.txt` files (`src/**/*.{nss,json}`), the command says so, and gives the `include` line to add. With `--json`, this is `left_out` and `include`. `validate` and `generate` say it too. Where one `include` line would take in the files of another target, `include` has several lines with a comma between them. For a window that only another target (a hak, for example) packs, `validate` names that target. `left_out` can list such files, and `include` is absent if there is no line to add. |
| `mg nui validate MODULE NAME` | Checks a NUI window as the NUI Creator does: the layout is what the game's NUI functions take, and every bind has a value. The command prints each problem. If there are errors, it fails. It changes nothing. With `--json`, the result has `errors`, `warnings`, and `findings` (each with `severity`, `path`, and `message`). |
| `mg nui generate MODULE NAME` | Writes the window's scripts and saves, as **Build & Compile** does in the NUI Creator. It writes the include that opens the window (`NAME_o.nss`) and the window's event script (`NAME_e.nss`, compiled). The event script keeps the code that you wrote in it. The command also compiles again the scripts that include the opener, as `mg compile` compiles them. What was compiled is remembered in the same place. The window's scripts are all or none. ...or the opener or event script does not compile. If a script of yours includes the opener and does not compile, the command prints it, and that script keeps the compiled script that it had. The command builds and saves the window all the same, and the command fails, as `mg compile` does, so that a pipeline stops there. With `--json`, the result has `failed` and `errors`, as `mg compile` gives them. `--dry-run` checks and compiles, lists the resources, and writes none. `--ndb` also makes the debug file of each compiled script, as `mg compile --ndb` does. To see the window in the game, use Build › Test Module. A window can send its events to the module's own event script (`event_function` in its settings). Such a window gets `NAME_e.nss` as an include instead. The include is compiled through a caller, with the scripts that include it. A bare `return;` in a handler's section then becomes `return TRUE;` there. In a script of its own, `return TRUE;` or `return FALSE;` becomes `return;`. The command prints each change with its section and line. With `--json`, the result has `returns`, each with `section`, `line`, `was`, and `now`. |
| `mg nui render MODULE NAME` | Draws a NUI window into a PNG, as the NUI Creator's preview draws it. It uses the game's skin, pictures, and fonts from the installation and from the module's haks. Nothing is selected. `-o FILE` sets the file (the default is `NAME.png`). `--scale S` is the UI scale: 1 is 100%, from 0.25 to 4. The picture has S pixels for each point. `--size WxH` is the window's size in points, in place of the size from its geometry. `--state STATE[:ID[@ROW]]` draws a control in a state. With an ID, it draws that control. In a list, it draws the control of every row. With `@ROW`, it draws a list's control in that row only, counted from 0. Without an ID, it draws every control in that state. The states are `normal`, `hover`, `pressed`, and `disabled`, as the State list of the Creator's View popover shows them for the selected control. Give the option again for more (`--state hover:send --state disabled:cancel --state pressed:read@2`). A row's state wins over its ID's state, and an ID's state wins over the state of every control. A control disabled by its ID disables what is in it. A control that its binds disable stays disabled. `--binds FILE.json` sets binds as a script would with `NuiSetBind`, in place of their first values. The file is one JSON object of names and values. A value is a string, a number, a boolean, an array for a list's rows, `{"r","g","b","a"}` for a color, or `{"x","y","w","h"}` for a rectangle. With this option, a list is drawn with the rows that a character would see. The command says if no property reads a bind. It also says if a value is one that the properties that read the bind do not take, as the checks say it of a first value: a color without its `a`, or text for a list's row count. A number where text is bound is drawn as text, and the command says nothing. `--variant NAME` shows a swap layout variant (a key of the settings' `views`) in its group, or as the whole window. It shows the variant in place of what the group holds at first, as `NuiSetGroupLayout` would. Give the option again for variants of other groups (`--variant details --variant notes`). The whole window's variant comes first, then the others in the order given, so a group that a variant holds can show another variant. The command refuses these: an ID that no control has; a row that its list does not have (or `@ROW` for a control in no list); a variant that the window does not have; two variants for one group; and a state given twice. MODULE can instead be a window's `NAME.jui` file alone, with the `NAME.txt` and the pictures that it names beside it. The command needs a GPU. It chooses the graphics backend automatically. To require a particular one, add `--backend vulkan`, `--backend dx12` (Direct3D 12), or `--backend metal`. If it is unavailable, the command fails without writing the PNG. A recognized `WGPU_BACKEND` environment setting overrides the option. The command says when this happens. The JSON report gives the backend used in `backend`. Without the game, it draws without the skin and says so. It is the preview, not the game: you see spacing and events in Test Module. The command changes nothing. |
| `mg nui layout MODULE NAME` | Shows where the preview puts each control of a NUI window, by the same layout that `render` draws. For each element, it gives: its JSON pointer; `kind`; `id`; the binds that it reads; the text that it shows (a text field's value, or its placeholder while the field is empty); and `x`, `y`, `w`, `h` in the window's points, with the window's top left corner (title bar included) at 0, 0. It also gives whether the element is `hidden`, `zero_sized`, `clipped`, `out_of_view`, `overlaps` a neighbor, or cuts its text (`cut_text`). The canvas lays neighbors out apart. So `overlaps` finds only what the element's own layout puts over another element, not where the game would lay the window out differently. For text that runs past the bottom of a box that does not scroll, the command also gives `needs_height`, the height in points that shows all of the text. It gives the element's `state` when the state is not normal (`hover`, `pressed`, `disabled`). Each row of a list has its own entries, also the rows out of the list's view. Those rows are `out_of_view` where scrolling would bring them into view. The command gives the first 512 rows of a list, and 4,096 rows of a window's lists together. A list inside the row of another list has the rows of it that this row shows. The command names a list with rows left out in `issues`. It also gives the window's `width`, `height`, `body`, its `title`, and whether the title is longer than its bar and cut (`title_cut`). In `issues`, it gives the pictures and fonts not found, and what it says of the binds that you gave. `--scale`, `--size`, `--state`, `--binds`, `--variant`, and a `.jui` file work as for `render`, so that the rectangles are those of the picture. With a variant, paths are of the window as it is shown. Without `--json`, the command prints one line for each control. The command refuses a JUI that reads as JSON but is not an object (a list, a number), as the editor refuses it. `render` refuses it too. The command does not need a GPU. |
| `mg nui schema` | Prints the form of a window's settings file (`NAME.txt`, `moonglow.nui/1`) as a JSON Schema. It gives each key with its type, default, and use, and the form of each handler. `--jui` prints the layout's form (`NAME.jui`) as a JSON Schema, made from the checks' own tables. It gives the window's properties and the properties of each control by its `type`. For each property, it gives the kind of value that it takes, and whether a bind can give it or `nw_inc_nui` makes it static. For what the checks hold beyond that, see `validate`. `--layout` prints a new window's layout, and each control as the Creator adds it, without a width. Its description says what that makes of the controls. Most controls keep 150 points. Labels, lists, and layouts take their column's width. A column is as wide as its widest control, not as wide as the window. |
| `mg nui import MODULE SOURCE…` | Brings NUI windows into the module and saves. For each window, it brings the layout, the settings (when they are the Creator's), and the source of the event script (`NAME_e.nss`). The sources are `.jui` files (with what is beside them), folders, ERF archives (`.erf`, `.hak`, `.mod`), or zip files, as the NUI Creator's **Import…** brings them. The command does not bring the opener and the compiled scripts: `generate` writes them. If the module has a window of that name that is different, the command refuses it, unless you give `--replace`. `--dry-run` lists the resources. The command checks each window as `validate` checks it. |
| `mg haks MODULE` | Shows what the module's haks provide, where they conflict, and which game resources they override. |
| `mg haks MODULE --usage` | Shows which resources of each hak the module reaches, and which resources nothing reaches. The module reaches: the tilesets, tiles, edge tiles, and replacement textures of areas; the looks and sounds of objects and blueprints; scripts, and what their strings name; the textures and materials of every model; and the icons and visuals of the feats, spells, skills, and classes of a used table. The command prints one line for each hak: used of all, bytes used of all; unused, shadowed, not judged. With `--json`, it gives each resource used, with what reached it first ([Modules](03-modules.md#what-the-module-uses-of-its-haks)). |
| `mg minimap MODULE AREA OUT.png [--size PX] [--map-notes]` | Makes an area's minimap as a PNG, laid out as the game's map draws it. `PX` is the pixels for each tile, from 1 to 1024. The picture is at most 256 MiB, 8192 by 8192 pixels. The game's largest area, 32 by 32 tiles, reaches this size at 256. `--map-notes` marks the area's enabled map notes, as the game's map does. With `--json`, `map_notes` lists the tag, the text, and the place in the picture of each note. |
| `mg minimap MODULE AREA… --to FOLDER [--all] [--force]` | Makes the minimaps of several areas (`--all`: every area), each as `AREA.png` in `FOLDER`. The command writes over files of those names there only with `--force`. |
| `mg nwsync MODULE REPOSITORY` | Publishes the module's haks and talk table for NWSync into a repository folder, as `nwn_nwsync_write` does. The options are: `--with-module` (with `--name`, `--description`, `--uuid`); `--group-id`; `--no-latest`; `--limit-file-size MB`; `--force`; `--dry-run`; `--level N`; and `--write-origins`. `--level N` is the zstd level of the data files, 1 to 22. By default it is 3, the default of `nwn_nwsync_write`. `--write-origins` also writes the manifest's origins file (`manifests/HASH.origin`), as `nwn_nwsync_write --write-origins` does. This file gives each hak and file by the name of its file, with the resources that it gave. It tells Moonglow's reader which of the module's haks the manifest holds (`origins` and `origin_containers` in the JSON). The command prints the manifest's hash. `--upload` then sends the folder to the web server by the project's `[nwsync] upload`. `--upload "COMMAND"` sends it by that command. The upload command runs in the folder once for each part: the data, then the manifests, then `latest` (left out with `--no-latest`). Each part runs after the part before it succeeded, and its output goes to standard error. Give `--upload` after the folder, or as `--upload=COMMAND`, because the command takes a word after `--upload` for its command ([Uploading to the web server](09-build-and-test.md#uploading-to-the-web-server)). |
| `mg nwsync-prune REPOSITORY` | Tidies an NWSync repository, as `nwn_nwsync_prune` does. It removes the data files that no manifest names and that were written more than `--min-age` seconds ago (two weeks by default). It also removes the folders that these files leave, and the `.json` of manifests that were taken away. It says what it cannot repair: `latest` that names no manifest, a manifest without its `.json`, or a data file that a manifest needs and that is missing. `--dry-run` says what would go. First delete the manifests that no server names any more ([Publish to NWSync](09-build-and-test.md#publish-to-nwsync)). `--upload "COMMAND"` then sends the folder as `mg nwsync --upload` does, but the manifests before the data. `rsync -a --delete {part} …` takes away on the server what the prune took away, a manifest before its data. |
| `mg nwsync-status [MODULE]` | Shows what of a module's [NWSync content](09-build-and-test.md#nwsync-content-instead-of-haks) is here. It shows the manifest of the server that the module's project names (`[nwsync] source`). `--source URL` gives another server, or a repository folder (a path from where `mg` runs, or `file://…`). With `--source`, the command does not take the project's pinned manifest, which is the manifest of its own server, and it says so. `--manifest latest\|SHA1` chooses the manifest. The command shows where it found the manifest, the manifest's resources and data files, and how many of those the game's NWSync storage has. It only reads this storage. `--user-dir` and `--no-user-dir` work as for the other commands. It shows how many Moonglow's cache has (`--cache DIR`), how many neither has, and whether the server publishes its origins file. The command asks no server, unless you give `--online`. `--online` first asks the server for its latest manifest, and downloads the manifest alone. It signs in where `.moonglow/user.toml` has a [sign-in](09-build-and-test.md#a-private-server) for the server. The command says that it signed in, but never shows the sign-in (JSON `signed_in`). |
| `mg nwsync-pull [MODULE]` | Downloads a module's NWSync content. It downloads the server's latest manifest (or the pinned one), and the data files that neither the game's NWSync storage nor the cache has. It downloads them into the cache, never into the game's storage. `--jobs N` sets how many files it downloads at once (8). It checks each file against its SHA-1. `--sample N` downloads only N files. What was downloaded stays: run the command again to continue. If the server is out of reach, the command uses the newest manifest here, with a warning. It signs in as `nwsync-status --online` does. If a data file could not be downloaded, the command fails, after it says which file. |
| `mg nwsync-haks [MODULE]` | Writes a module's haks and talk table from its [NWSync content](09-build-and-test.md#testing-with-nwsync-content), as `mg serve` does for its server. If the server publishes an origins file, the command writes each hak that the origins file names, with what the file lists. If the server publishes none, the command spreads the manifest's resources over the module's haks that are not on disk, each under 2 GiB. If a hak or talk table on disk is newer than the manifest, the command does not write it. It says that it used the file on disk over the manifest. The feminine talk table comes with the table. The command reads from the game's NWSync storage and from the cache. For what neither has, run `mg nwsync-pull` first. The command writes into the cache. It does not write again a hak that it wrote before, for this manifest or another. It shows each hak, whether it was written now, and how long it took. `--out DIR` puts them in `DIR/hak` and `DIR/tlk`, as hard links, or else as copies. `--copy` makes copies. The command makes each file beside the file that it replaces, and moves it into place. `--out` does not put them in your own NWN folder: the command refuses that folder, whether the game is installed or not. `--all` writes every hak that the origins file names. `--jobs N` sets how many at once (4). `--source`, `--manifest`, and `--cache` work as for `nwsync-status`. Without a module, but with `--source` and an origins file, the command writes every hak that the file names. |
| `mg nwsync-cache-prune [MODULE]` | Takes out of Moonglow's NWSync cache what no kept manifest needs: data files, written haks and talk tables, and manifests and their files ([Cleaning up the cache](09-build-and-test.md#cleaning-up-the-cache)). The command keeps: the module's manifest and the manifest that it pins; the newest manifest that each server named; and the last `--keep N` manifests used. `N` is the project's `[nwsync] keep`, or else 3. What changed within `--min-age HOURS` (1) stays. `--dry-run` says what would go. `--cache DIR` sets the cache. If a server's latest manifest, or a manifest used lately, cannot be read here, the command passes over it and says so (`passed_over` in the JSON). The command never touches the game's NWSync storage. It is not `mg nwsync-prune`, which tidies a server's repository. |
| `mg attach MODULE FILE…` | Copies haks and a talk table into the user folder's `hak` and `tlk`. They can come from anywhere, or from the `.zip`, `.7z`, or `.rar` archive that they came in. The command lists the haks at the top of the module's hak list in the order given, names the talk table, and saves. `--replace` replaces different files of the same names there. |
| `mg serve MODULE` | Runs the module in the game's dedicated server and prints its logs. `--no-nwsync` takes the haks and talk table from disk, not from the project's NWSync server. See [Running a module in the server](#running-a-module-in-the-server). |
| `mg test MODULE [--filter TEXT]` | Runs the module's `test_*` scripts in the server and reports what they assert. `--no-nwsync` works as for `mg serve`. See [Testing scripts in the server](#testing-scripts-in-the-server). |
| `mg watch PROJECT --dev-dir FOLDER` | Follows a module kept as files while you edit it. The command puts changed scripts (compiled) and blueprints into a development folder. `--no-nwsync` with `--serve` or `--test` works as for `mg serve`. See [Following a project as you edit](#following-a-project-as-you-edit). |
| `mg compile MODULE [--uncompiled] [--all] [--ndb]` | Compiles the module's scripts and saves the module. It compiles the scripts changed since they were last compiled, by `mg compile` or by Compile All Scripts in the window. Both remember this in Moonglow's data folder, not in the module. `--all` compiles every script. `--uncompiled` compiles only the scripts without a compiled version, and remembers them as compiled too. `--ndb` also makes the debug file (`.ndb`) of each script, and compiles again a script that has none. If a script does not compile, the command prints it, saves what compiled, and fails. It also fails with `--json`, whose `failed` and `errors` say which script. So a pipeline stops there. |
| `mg export MODULE NAME.EXT… -o OUT.erf` | Exports resources with what they use (`--keep-factions`, `--comment`). The archive's description says what it was made from: the git commit, Moonglow's version, and the module. |
| `mg export MODULE NAME.EXT… --files -o FOLDER` | Writes the named resources as loose files in FOLDER. A script comes with its compiled `.ncs` and `.ndb`, and an area with its `.git` and `.gic`. This is for the game's `development` or `override`, or for a server's. |
| `mg import MODULE PATH… [--overwrite] [--dry-run]` | Imports an archive, or loose files and folders, into the module, and saves the module. For an `.erf` alone, the command says what a Moonglow export was made from. It warns if the module's git checkout is now at another commit. Each loose file is a resource by its name (`guard.utc`). A folder gives its files with those of the folders in it, as `mg export --files` writes them. Without `--overwrite`, the command keeps the resources that the module has, and names them. The command refuses what is not a resource of a module, and says why: no ResRef, no type, a GFF that does not read as its type, a resource given twice, `module.ifo`, or an archive among files. File › Import Files refuses the same. If a script comes without its compiled script, the command compiles it, with the scripts that include it. It names a script that does not compile. `--dry-run` says what the command would do and saves nothing. The JSON has `added`, `replaced`, `skipped`, `new_areas`, `refused` (`file`, `why`), `compiled`, `not_compiled`, and `warnings`. |
| `mg refs MODULE NAME.EXT` | Shows where a resource is used, and the script strings that spell it. `--tag` does this for a tag. For a script, it also shows the cells of the game's 2DAs that run it, as the module sees them (`run by the game\tspells.2da row 12, ImpactScript`, if the game is found). It also shows the project file's `[used]` glob that counts the script as used. The command shows the line of a script string in the codepage that the game reads scripts in, as `mg lsp` reads them. That is by your user folder's `settings.tml` (Windows-1250 for a Polish game), or by the module's own `encoding.2da` table. The command does not change the bytes of the scripts. |
| `mg rename MODULE NAME.EXT NEW` | Renames a script, area, conversation, or blueprint everywhere, and saves. `--strings` changes script strings too. A script's name in the module's own 2DAs follows (`in_tables` in `--json`). The command warns of the cells of the haks' tables that still name it (`hak_cells`). `NEW` is letters, digits, and `_`, made lower case, as Aurora writes ResRefs. The command refuses any other character. A NUI window (`NAME.jui`) goes with its settings and its two scripts, and the scripts that open it follow. The command builds the window again under its new name, as `mg nui generate` builds it. With `--json`, the result has `built`, and `compiled` with what did not compile. If a script of yours opens the window and does not compile under the new name, the command prints it. That script is left without a compiled script, because the one it had was of its text before the rename. The command renames, builds, and saves the window all the same, and it fails, as `mg nui generate` does, so that a pipeline stops there. It also fails, with the rename saved, if it cannot build the window under its new name at all. The warning says why: run `mg nui generate`. |
| `mg update-instances MODULE [NAME.EXT…]` | Makes placed objects again from their blueprints, and saves. If you name no blueprints, it does this for all of the module's blueprints, as **Edit › Update All Instances** does. `--area AREA` does this for one area. |
| `mg bake-walkmesh MODULE --area AREA --object N…` | [Bakes](04-areas.md#selecting-and-arranging-objects) the walkmeshes of placed placeables to their visual transforms, as **Position › Bake Walkmesh to Transform** does, by the project's `[bake]`. For each placeable, the command makes a copy of its model in the project's hak and a row in the rows file. It sets the placeable's Appearance to that row, and saves. `N` is the placeable's number in the area's list, from 0. `mg find MODULE --type utp --area AREA` gives it. Several placeables share one bake if their transform is the same. `--unbake` sets each one back to the row that it copies. `--dry-run` says what the command would make, and writes nothing. |
| `mg dialog-export MODULE NAME.dlg OUT [--language CODE]…` | Writes a conversation as plain text, CSV, Twine, or Ink. The extension of `OUT` (`.txt`, `.csv`, `.twee`, `.ink`) sets the format. A CSV has a column for each language that its lines have text in (`text_fr`, `text_de_f`…). `--language fr` adds a column to translate into. `mg dialog-import` reads these files back. |
| `mg dialog-export MODULE NAME.dlg… --to FOLDER --format FORMAT` | Writes several conversations into a folder. The command makes the folder if it is missing. Each conversation goes into a file of its own, named after the conversation: `NAME.ink`, `.twee`, `.txt`, or `.csv` for `--format ink`, `twine`, `text`, or `csv`. The module tree's [Export as Ink… and the rest](02-main-window.md#the-module-tree) write them the same way. `--all` writes every conversation of the module. The command writes over files of those names in the folder only with `--force`. Without it, the command writes nothing and names the files. If the module does not have a name that you give, the command says so, writes the others, and fails. With `--json`, the result has `written` (each with `conversation` and `file`) and `failed` (each with `conversation` and `error`). |
| `mg dialog-import MODULE FILE [--name NAME] [--force]` | Reads a Twine or Ink story into the module as a conversation named after the file (or `--name`), and saves. Or it reads the text of a CSV export back into its conversation, and saves. A story replaces a conversation of that name only with `--force`. Without it, the command fails and writes nothing. Where the story says none, that conversation's end scripts and other [settings of its own](06-conversations.md) stay. |
| `mg replace MODULE FIND WITH` | Replaces text in the module's names, descriptions, conversations, and journal, and saves. The options are `--match-case`, `--whole-word`, `--only names,journal,…`, and `--dry-run`, which only lists the strings. `--only` also takes `tags`, `resrefs`, `variables` (names and string values), `fields` (the other text fields), and `all`. `resrefs` does not include a resource's own name: `mg rename` renames that. `--regex` makes FIND a regular expression, and WITH can name its groups (`--regex '^wp_(.*)_1$' 'WP_${1}_EXIT'`). The command warns if it makes a tag that another object has, as `mg set` warns of it. |
| `mg set MODULE NAME.EXT FIELD=VALUE…` | Sets fields of a resource and saves. A field is a path from the resource's root (`Tag`, `/ClassList[0]/ClassLevel`), and it keeps its type. `--remove FIELD` takes a field away. `--dry-run` prints the change and makes none. `--plugins DIR` (repeatable) and the project's own plugins, as you allowed them, look at what is saved, as before a save in the window. A refusal is an error, and the command writes nothing. A warning is a note ([what plugins do by themselves](15-plugins.md#what-plugins-do-by-themselves)). |
| `mg apply MODULE EDITS.json` | Applies a file of edits (below) and saves. It applies all of them, or none if one does not apply. `-` reads standard input. `--dry-run` only checks. `--plugins DIR` works as for `mg set`. Both commands warn of a tag that they put on more than one object of the module, as the window's [Duplicate Tags](04-areas.md#duplicate-tags) says it. With `--strict` (also on `mg set`), a plugin's warning of the save stops it too, as a refusal does. |
| `mg areas MODULE [AREA…]` | Lists the module's areas. These options narrow the list: `--match TEXT` (every word of it in the name, tag, or ResRef); `--tileset`; `--interior` or `--exterior`; `--underground` or `--above-ground`; and `--natural` or `--artificial`. These options narrow it by what the areas hold: `--where FIELD=VALUE` (a field of the area or of its sounds and music, with `*` as in tags, and a row by its label or name too); `--where-var NAME=VALUE` (a variable, with its value if given); and `--music ROW` (by day, by night, or in battle). These options make each change to each of those areas, and save: `--set FIELD=VALUE`, `--var NAME=VALUE`, `--remove-var NAME`, `--static-placeables` or `--dynamic-placeables`, `--grass MATERIAL:TEXTURE:DENSITY:HEIGHT[:R,G,B[:R,G,B]]`, `--remove-grass MATERIAL`, `--tileset-grass yes|no`, `--lighting-scheme SCHEME` or `--lighting NAME`. `--dry-run` only lists the changes. `--all` changes every area. A field that holds a row also takes the row's label or name (`--set MusicDay=mus_cave`, `LoadScreenID=...`). `--names` shows the rows changed by name, `57 (Cave)` (`from_name` and `to_name` in the JSON). |

A module is a `.mod` archive, a module folder, or a nasher project.
`mg compile` and `mg import` write the module in place. For an archive,
the command keeps the previous version beside it (`mymodule.mod.bak`).
A `.mod` is read and written as the `.mod`, as the game's server reads
it. This is so even if a folder of its name is beside it, with its name
in any case. (The window asks about such a folder.) The command then
says so in a note (in the JSON's `notes` too), and says that it leaves
the folder as it is. To work on the folder, name the folder. A command
that saves a module folder leaves as it is what another program changed
in the folder meanwhile, as the window does.

A command that changes blueprints keeps the module's custom palettes, as
a save in the window does ([the custom palettes](05-blueprints.md)).
`mg set`, `mg apply`, `mg import`, `mg replace`, `mg rename`, and
`mg plugin run` bring the palette entries of the blueprints that they
changed up to date: a name, a category, and a creature's challenge rating
and faction. They say how many palettes changed. The command reads the
game for the names. A module without custom palettes does not get custom
palettes made. Without a game installation, the command leaves the
palettes for the next save in the window or a Build, and says so in a
warning.

For example, this command finds every placed creature in the area `keep`
whose tag starts with `GUARD` and that has no OnSpawn script set:

```text
mg find mymodule.mod --type utc --placed --area keep --tag 'GUARD*' --where ScriptSpawn=
```

These commands find every item, in a blueprint, placed, or carried, with
a variable whose name has `sDeidad` in it. Then they find every item that
gives a bonus to Hide:

```text
mg search mymodule.mod --var '*sDeidad*' --type uti
mg search mymodule.mod --property 'skill bonus' --subtype hide
```

These commands find fighters without Alertness. (`--not` goes before the
condition that it leaves out.) Then they find creatures that are fighters
or have the feat:

```text
mg search mymodule.mod --class fighter --not --feat alertness
mg search mymodule.mod --any --class fighter --feat alertness
mg search mymodule.mod --spell heal --spell-class cleric --haks-and-game
```

## Setting fields, and edit files

`mg set` changes fields of one resource, and it changes nothing else in
the resource:

```text
mg set mymodule.mod guard.utc Tag=GATE_GUARD '/ClassList[0]/ClassLevel=5'
```

- You name a field by its path from the resource's root. The path is its
  label, or a path through lists, as `/List[item]/Label`. Items count
  from 0. In a shell, put the brackets in quotes.
- A field keeps the type that it has. If the resource does not have the
  field, the field takes the type that the game's files give it, or the
  type that you give: `MyFlag:byte=1` (`byte`, `char`, `word`, `short`,
  `dword`, `int`, `dword64`, `int64`, `float`, `double`, `cexostring`,
  `resref`, `cexolocstring`).
- Text that you set on a name or a description becomes its English text.
  Its talk-table reference and its other languages stay.
- `--remove FIELD` takes a field away.
- You can set the faction of a creature, placeable, door, or encounter to
  0, or take the faction away, which the game reads as 0. The command
  sets it, and warns of it, because the PC faction is the players' alone.
  Verify warns of it after that (`pc-faction`). Verify does not warn of a trigger's faction.
- `--dry-run` prints each field as it was and as it would be. With
  `--json`, the change under `"command"` is an edit file.

`mg apply` reads an **edit file**. Every change that the editors make is
one of these six edits. So a script can write any change as data, and
Moonglow applies it as the editors would.

```json
{ "version": 1, "label": "Promote the guard", "edits": [
  { "op": "set_field", "resource": "guard.utc", "field": "/Tag",
    "value": { "type": "cexostring", "value": "GATE_GUARD" } },
  { "op": "remove_field", "resource": "guard.utc", "field": "/Comment" },
  { "op": "insert_item", "resource": "guard.utc", "list": "/ClassList",
    "index": 1, "item": { "__struct_id": 2,
      "Class": { "type": "int", "value": 4 },
      "ClassLevel": { "type": "short", "value": 2 } } },
  { "op": "remove_item", "resource": "guard.utc", "item": "/ClassList[0]" },
  { "op": "set_resource", "resource": "on_spawn.nss",
    "text": "void main() { }" },
  { "op": "remove_resource", "resource": "old_guard.utc" }
] }
```

- When you insert, remove, or reorder objects in a top-level `.git` list,
  `mg apply` keeps the corresponding rows in the area's existing `.gic`
  file aligned. If the same command also edits a comment by index in
  that list, include the matching `.gic` list edits or use separate
  commands. See [editing lists in plugins](17-plugin-api.md#ctxedit).
- Values and list items are written as `mg gff` writes them (the JSON of
  neverwinter.nim and nasher).
- An edit can have a `"note"`: words for people about what the edit is
  for. For example, the conflict file of `mg merge-gff` says which
  conflict each edit is of. `mg apply` reads past the note. It refuses
  any other key that it does not know, because such a key is most likely
  a misspelling.
- `set_resource` takes `"text"`, `"base64"` (any bytes), or `"gff"` (a
  whole GFF as `mg gff` prints it).
- In a path, a label's `/`, `[`, `]`, and `~` are written `~1`, `~2`,
  `~3`, and `~0`. An empty label is written `~e`.
- Edits apply in order, each to what the edit before it left. If one edit
  does not apply (no such resource, a path that leads nowhere, no such
  item), nothing changes, and the error says which edit.
- The command applies the edits as you give them. It does not compute
  again the values that Moonglow's editors keep in step, for example an
  item's cost.

## Several areas at once

`mg areas` does from the command line what **Edit › Edit Areas Together**
does in the Edit Areas Together tab (see
[Areas](04-areas.md)). Without a change, it lists the areas that you
chose: ResRef, name, tileset, and kind. It lists every ARE that the
module holds. It warns of an ARE that the area list (`Mod_Area_list`)
leaves out, because the game does not load that area (`listed` in the
JSON). It shows names as the module tree shows them. That is the talk
table's string if an area has no name of its own, and the name in
another language if the area has no English name.

```text
mg areas mymodule.mod --underground
mg areas mymodule.mod --underground --set MusicDay=57 --set MusicNight=57 --dry-run
mg areas mymodule.mod --tileset tdc01 --set SunFogAmount=8 --set SunFogColor=0x201810
mg areas mymodule.mod cave1 cave2 --var nSpawnLevel=4 --remove-var bOld --set Natural=yes
mg areas mymodule.mod --all --static-placeables --dry-run
mg areas mymodule.mod --tileset tin01 --grass Wood:grass:2:0.4 --tileset-grass no
mg areas mymodule.mod --interior --lighting-scheme InteriorDark --set SunFogAmount=4
mg areas mymodule.mod --where-var 'tdod_rental' --music mus_cave --set MusicNight=mus_cave
mg areas mymodule.mod --where 'Fog*=0' --where OnEnter=kz_enter
```

- **`--lighting-scheme SCHEME`** gives a lighting scheme, as Area
  Properties' Lighting Scheme gives it. The scheme is an
  `environment.2da` row: by number, by a label such as `InteriorDark`, or
  by the name that the list shows, such as `Interior Dark`. The scheme
  sets the area's sun and moon colors, fog, shadows, day and night, and
  weather. It also sets each tile's lights, picked at random from the
  scheme's colors, as the toolsets pick them. The option reads the game's
  `environment.2da` (with the table of the module's haks over it), so it
  needs the game installed (`--root`). The command applies the scheme
  before `--set`, which can change what the scheme set. The command lists
  each area with its `LightingScheme` and how many tiles' lights changed.
  The command picks the tiles' lights with a number that it prints, also
  for a `--dry-run` (`seed` in the JSON). **`--seed NUMBER`** picks them
  in the same way again. So the lights of a dry run are the lights of a
  run with its number, and you can make a run again with the same result.

- **`--lighting NAME`** gives lighting kept in Moonglow (Area Properties ›
  Visual › Saved Lighting, by its name: `--lighting "Damp Crypt"`), or a
  file of it (`dusk.lighting.json`, anywhere), as Saved Lighting gives
  it. It sets the settings of the Visual page that the lighting keeps.
  The tiles' lights stay as they are, unless you give
  **`--tile-lights`**. With it, the command picks each tile's lights at
  random from the colors kept with them (`--seed` picks them again). The
  command applies this option after `--lighting-scheme` and before
  `--set`. The kept lighting is in Moonglow's data folder, in `lighting`.
  `MOONGLOW_DATA_DIR` names another data folder.

- **`--grass MATERIAL:TEXTURE:DENSITY:HEIGHT[:R,G,B[:R,G,B]]`** gives
  each area grass of its own on a surface material, in place of what
  grows there, as the game's `SetAreaGrassOverride` sets it. The material
  is a `surfacemat.2da` row, by number or label. The grass has a texture,
  a density (tufts for each square meter), a height (meters), an ambient
  color, and a diffuse color. A color is red, green, and blue, each 0 to
  1. If you leave out the diffuse color, it is the ambient color. If you
  leave out both, both are the game's grass color, 0.5,0.6,0.3. If an
  area already has grass for the material, the command changes that grass
  in place. **`--remove-grass MATERIAL`** takes it off.
  **`--tileset-grass no`** turns the tileset's grass off, and `yes` turns
  it on. The grass is kept in the area's GIT, where the game reads it.
  See [Areas](04-areas.md#grass).

- **`--static-placeables`** sets Static on the placeables of each area
  that lose nothing by it. It does not set Static on these placeables:
  Useable placeables; those that a visual transform changes; those with a
  script, conversation, trap, inventory, or animation switched on;
  flickering lights that Custom Light made (where the game's data can be
  read); those with variables; those that the project file keeps dynamic;
  and those whose tags the module's scripts name as text. See
  [Areas](04-areas.md#static-placeables-many-at-once). The command names
  each placeable left dynamic, with the reason (a note, and
  `left_dynamic` in the JSON). **`--dynamic-placeables`** clears Static on
  every placeable.

- **`--set FIELD=VALUE`** sets one of these: a field of the area's
  `.are`, by its label (`SunAmbientColor`, `MoonFogAmount`, `ChanceRain`,
  `OnEnter`, `LoadScreenID`, `NoRest`…); a field of its ambient sounds and
  music (`MusicDay`, `MusicNight`, `MusicBattle`, `MusicDelay` in
  milliseconds, `AmbientSndDay`, `AmbientSndNight`, `AmbientSndDayVol`,
  `AmbientSndNitVol`, `EnvAudio`); or a flag (`Interior`, `Underground`,
  `Natural`: `yes` or `no`). Each area keeps its other flags. A field
  keeps its type, and the command refuses a value that does not fit it.
  Numbers can be hexadecimal: colors are `0xBBGGRR`. Music and sounds are
  rows of ambientmusic.2da and ambientsound.2da.
- **`--var NAME=VALUE`** sets a scripting variable on each area. Each
  area keeps its other variables. The variable's type is the type of the
  area's variable. If the area does not have one, the type is the one
  that the project's `variables.toml` describes it with. If there is no
  description, the type is what the value reads as. `NAME:int=`,
  `NAME:float=`, or `NAME:string=` says which type. The command says so
  if you give a type against the description, and if the variable is
  described for other objects than areas. **`--remove-var NAME`** deletes
  a variable.
- The command makes all the changes, or none. If it cannot make a change
  to one of the areas, it stops before it saves anything. The output
  lists each change (`area`, field, `from -> to`). If an area already has
  a value, the command does not list that area for it.
- This command does not set names and comments, which are each area's
  own. (`mg replace` changes text in names.) It does not set list fields
  one by one, for example a tile's own lights. Variables are for `--var`.
  `--set Tag=…` sets the tag that you give on each area. The command
  warns of a tag that is now on more than one object, as `mg set` does.

## Running a module in the server

`mg serve MODULE` starts `nwserver` on a `.mod`, a module folder, or a
nasher project. It does this on Linux and Windows, because the game has
no server for macOS. The command packs a folder or a project first,
because the server loads only an archive. For the packed copy, the
command compiles the scripts that have no compiled script, or that
changed since they were last compiled (by `mg compile` or by the
window), as `mg build` would. The server runs only compiled scripts. The
command says which script does not compile. The sources stay as they
are. If a project keeps its own talk table as JSON, the command makes it
into the server's `tlk` folder, in place of the one in your tlk folder.
If the project keeps several, the command uses the game's language.

- **Private unless asked.** The server is not listed. `--public` lists
  it. The server gets random player, DM, and admin passwords, and the
  command prints them. `--player-password`, `--dm-password`, and
  `--admin-password` set them. The server still looks up Beamdog's master
  server when it starts, listed or not.
- **Its own user directory.** The server's vault, database, settings,
  and logs stay in `runs/serve` under your Moonglow data folder. On Linux
  this is `$XDG_DATA_HOME/moonglow` or `~/.local/share/moonglow`, on macOS
  `~/Library/Application Support/Moonglow`, and on Windows
  `%APPDATA%\Moonglow`. Set `MOONGLOW_DATA_DIR` to use another data folder.
  Each module reuses its folder. Concurrent runs get separate numbered
  folders (`-2`, `-3`, and so on). If the command cannot find the data
  folder or lock a run folder, it stops. Older runs in the system's
  temporary folder stay where they are.
  The command links the module's haks and talk table into it from
  your NWN folder, which it only reads. `--dir FOLDER` names another
  folder. The command refuses your own NWN folder without
  `--real-user-dir`. With that option, the server gets the module as
  `NAME.moonglow.mod` in your `modules` folder. Your own `NAME.mod` and
  `NAME.mod.bak` stay as they are. The command uses symbolic links for
  haks and talk tables that it puts in your folder, or copies if it
  cannot make links. A later run can update a link. It leaves regular
  files in place, even copies from an earlier run. It uses a file with
  the same bytes and stops if it would have to replace one.
  The server's `development` folder is a link to yours (the user
  folder that `--user-dir` names, or the one that `mg` finds), as the
  game of Test Module has it. The command leaves your work there alone. If
  the `development` folder of a `--dir` has files of its own, the command
  keeps it, and the run says so. An empty one, as the server makes when it
  starts without the link, gives way. `--no-development` gives the server
  no `development` folder, and takes away a link that an earlier run
  made. `--no-user-dir` does the same. This is for a script that runs
  `mg serve` without naming a user folder, where the folder found is your
  own.
- **A module whose project names an NWSync server** (`[nwsync] source`,
  [NWSync content instead of haks](09-build-and-test.md#nwsync-content-instead-of-haks)):
  the command writes the haks that the server hands out from its manifest
  into Moonglow's cache. It hard links them into the server's `hak`
  folder, over any hak of the same name on disk. It also puts the
  server's talk table (and feminine table) into `tlk`, if the manifest has
  them. If data of the manifest is not downloaded yet, the run stops
  before the server starts: "the module's NWSync content (URL): N data
  files … are not downloaded yet: … run mg nwsync-pull". If a hak or talk
  table on disk is **newer than the manifest**, the command takes it from
  disk instead, and says so ("hak x on disk is newer than the NWSync
  manifest: used over it"). An older one stays under the manifest, as in
  the game. Without the server's origins file, the command never replaces
  a hak on disk with a slice of the manifest. The manifest is spread over
  the other haks. `--no-nwsync` takes everything from disk, as without a
  server, for this run. `mg test` and `mg watch` take this option too.
  `source = ""` in your own `.moonglow/user.toml` does this always.
- **What it prints.** The command shows the port, folders and log paths.
  It prints script messages from `WriteTimestampedLogEntry` and the
  engine's errors and warnings. `--marker TEXT` marks log lines that
  contain that text.
- **On Linux**, `mg serve` also prints the server's console. The console
  reports when the module has loaded. Type server commands such as
  `status`, `say` and `exit` here. You can also use commands from NWNX.
- **On Windows**, the server opens its own window. `mg serve` reads
  the logs in `logs` and asks the server which module is running.
  A server can answer on the port even if the module failed to load.
  The terminal accepts `/restart` and `/quit`. It also accepts `exit`
  and `quit` to stop the server. It cannot send console commands.
- **Restart and stop.** On either system, `/restart` starts the server
  again. `/quit` and Ctrl+C stop it. Moonglow sends `exit` on Linux and
  asks the server window to close on Windows. If it has to end the
  Windows process, the command warns you. The server may have lost
  its last log or database writes.
- **Until.** `--until TEXT` stops the server at the first log line with
  that text. `--timeout SECONDS` stops it after that time. If `--until`
  was not seen, that is a failure. `--restart-on-change` starts the
  server again when the module's file (or folder) changes.
- **NWNX.** If a module's project file uses NWNX (`[nwnx] use = true`
  and a `home`: [the project file](03-modules.md#the-project-file-moonglowtoml)),
  the command serves the module with NWNX. See [NWNX](#nwnx) below.
  `--nwnx DIR` runs the server with the NWNX in that folder, whatever the
  project says. `--no-nwnx` runs it without NWNX. `--env FILE` adds a file
  of `NAME=value` lines to the server's environment. These lines come
  after the project's lines, so the lines of the file win. `--preload
  LIBRARY` loads a library into the server (`LD_PRELOAD`, on Linux),
  beside the project's NWNX. Pass extra server options after `--`,
  for example `-- -maxclients 4 -servervault 1`. To list the server,
  use `--public`. Moonglow refuses `-publicserver` after `--`. On Windows
  it also refuses `-module`, `-userdirectory` and `-port` there.
- **`--json`** prints each of these as a line of JSON. The `event` is
  `started`, `passwords`, `ready`, `log`, `marker`, `console`, `engine`,
  `note`, `changed`, or `ended`. The last has `how` it ended and whether
  it `failed`, as `mg watch --serve` ends too. On Linux a `ready` event
  can come from a console line read during shutdown. On Windows the
  server must still be running to confirm `ready`. There are no `console`
  events on Windows.

### NWNX

[NWNX](https://github.com/nwnxee/unified) loads into `nwserver` alone,
on Linux, through the loader's `LD_PRELOAD`. A project that uses NWNX
says so in its project file. Then every server that Moonglow runs for
the module loads it: `mg serve`, `mg test`, `mg watch --serve`, and Test
Module's [local server](09-build-and-test.md#test-module-with-nwnx):

```toml
# moonglow.toml, the team's
[nwnx]
use = true
env = "dev/nwnx.env"        # NAME=value lines, from the project's root

# .moonglow/user.toml, yours
[nwnx]
home = "~/.local/opt/nwnx/current"   # Binaries/ and NWScript/
```

- **Who runs it.** `use = true` turns NWNX on for every builder who has
  a `home`. The team's file gives a default, and your file wins.
  `use = false` in your own file turns it off for you. `--nwnx DIR`
  takes that folder whatever the files say (with the project's `env`).
  `--no-nwnx` runs without NWNX.
- **What the server gets.** The server gets
  `LD_PRELOAD=<home>/Binaries/NWNX_Core.so` and
  `NWNX_CORE_LOAD_PATH=<home>/Binaries`, or the env file's own
  `NWNX_CORE_LOAD_PATH`, made whole from the project's root. Then it gets
  the env file's lines, then the lines of `--env`. A relative
  `NWNX_CORE_LOAD_PATH` in the lines of `--env` is from the current
  folder. Nothing of your own environment reaches a server that Moonglow
  starts, with NWNX or without, except `PATH`, `HOME`, the user,
  language, time zone, and temporary folder. So a setting of your shell
  does not load or post from a test: for example, an `LD_PRELOAD` of
  NWNX, an NWNX setting, or the address of a webhook. Give what the
  server needs with `--env`. That is by design, and it stays so. A
  server's environment is that short list, the project's NWNX, `--env`,
  and `--preload`, and nothing else. Nothing is written into the project.
  A `--preload` of NWNX's own core is the same core. Another library is
  preloaded beside it. The command refuses the core of another NWNX: pass
  `--no-nwnx` to preload it alone. With `--no-nwnx` (or no NWNX), a
  preloaded library is only a library. NWNX's checks are made where an
  `NWNX_Core.so` is preloaded, the project's or one that you give. A
  project can have no NWNX of its own while you give an `NWNX_Core.so`
  in an NWNX's `Binaries` folder with `--preload` (or with an `--env`
  `LD_PRELOAD` line). Then the command runs that NWNX as `--nwnx` with
  its folder does: it checks its scripts, plugins, and build with NWNX
  on. `--env FILE --preload ~/nwnx/Binaries/NWNX_Core.so` is the same as
  `--env FILE --nwnx ~/nwnx`.
- **Checked before the start.** An error stops the start, and a warning
  does not. These are errors: the home, `NWNX_Core.so`, or the env file
  is not there; or a plugin that the env file or `--env` switches on
  (`NWNX_<PLUGIN>_SKIP=n`) does not have its `NWNX_<Plugin>.so` in
  `Binaries`. A plugin that the module's scripts include and that the
  settings skip is a warning. The warning names the plugin and says how
  many scripts include it. The command reads the plugin of an include
  (`#include "nwnx_store"`) from the include's own `NWNX_Store` constant.
  The settings skip a plugin with `NWNX_CORE_SKIP_ALL=y` without its
  `_SKIP=n`, or with its own `_SKIP=y`.
  `NWNX_OPTIMIZATIONS_CACHE_SCRIPTS` is a warning while scripts are
  replaced as the server runs (`mg watch --serve`, Test Module). With it,
  scripts keep their first version, so `development/` and
  `NWNX_Util_AddScript` do not replace them. With NWNX off (or not on
  Linux), scripts that include an NWNX include or call `NWNXCall` are a
  warning, because those calls return nothing.
- **Checked as it runs.** NWNX's game build is compiled into it as
  numbers, so the command cannot read it from the files of NWNX. The
  server's first lines tell it (`Starting NWNX 8193.37-17`,
  `Build: 8193.37-17`). NWNX made for another game build is then an
  error, and NWNX stops the server itself. Another revision of the same
  build is a warning. These are errors: the loader's own message that it
  could not preload the core, and a server that loaded its module without
  ever saying `Starting NWNX`. Another library that the loader could not
  preload is a warning. On these errors, the command stops the server,
  because the server ran without NWNX, and the run fails. A plugin that
  NWNX failed to load is a warning.
- **Linux only.** On Windows and macOS, a project with `use = true` runs
  its server without NWNX, and the command says so.

## Testing scripts in the server

`mg test MODULE` runs the module's scripts named `test_*` (each with a
`main()`) in the server, and reports what they assert. A test includes
`mg_test`, which Moonglow provides. `mg test --include` prints it. A
module with its own `mg_test.nss` keeps its own:

```c
#include "mg_test"
void main()
{
    Describe("fighter");
    AssertEqualInt(GetHitDice(OBJECT_SELF), 0, "the module has no level");
    Assert(GetIsObjectValid(GetFirstArea()), "an area", "the module has none");
}
```

| Function | |
| --- | --- |
| `Assert(bCondition, sName, sDetail = "")` | Passes if the condition holds. |
| `AssertEqualInt`, `AssertEqualString`, `AssertEqualFloat(…, fWithin)` | Pass if the two values are equal. A failure says what the test got and what it expected. |
| `AssertValid(oObject, sName)` | Passes if the object is valid. |
| `Pass(sName)`, `Fail(sName, sDetail = "")` | Gives a result of your own. |
| `Describe(sGroup)` | Gives a name that the results after it are grouped under. |
| `TestPending()` | Says that one more part of the test asserts later. Call it in `main()`, once for each part. |
| `TestFinished()` | Says that the test, or one of its parts, has made its last assertion. |

- **Your module is not changed.** The tests run in a copy in a scratch
  folder. By default, `mg test` reuses a folder under `runs/test` in the
  same Moonglow data folder as `mg serve`. Concurrent tests get separate
  folders. In the copy, a driver becomes the module's OnModuleLoad script.
  The tests run your scripts as they are. The copy gets each script
  compiled that has no compiled script, or that changed since it was last
  compiled (by `mg compile` or by the window: what they remember). The
  run names the scripts whose compiled script in your module is not what
  their source compiles to now: changed since, or made by another
  compiler. (`mg compile` compiles them there.) The scratch folder links
  your `development` folder as the scratch folder of `mg serve` does (no
  link with `--no-development`). So what is there is also what the
  tests' server finds first. A script that does not compile now runs with
  the compiled script that it has, and the run says so. A script that has
  no compiled script stops the run, as a test that does not compile does.
  The command starts each test as an event of its own, half a second
  after the module's own OnModuleLoad script, which it runs too. A test
  that runs out of instructions, or that is not there, is an error, and
  it stops no other test. A test that stops inside its `main()` is an
  error too: for example, on a division by nothing, or on a function that
  the server does not have, as an NWNX function when NWNX is not loaded.
  In the copy, each test says when its `main()` has returned. A test that
  never says so did not run to its end, whatever it asserted. A test that
  ran to its end and asserted nothing passes, and the command says that
  it made no assertion.
- `--filter TEXT` runs the tests with that text in their name (`*` for
  any run of characters). `--tests FOLDER` adds the scripts of a folder
  to the copy. `--settle SECONDS` waits that long after the last test,
  for what tests assert later (`DelayCommand`). The run stops before
  then when each test has said that it is finished (see below).
  `--timeout SECONDS` (120) gives up after that time.
- The result is one line for each test, the failures with what the test
  got and expected, and a failing exit status if a test failed or did
  not run to its end. `--json` gives the same as fields (`tests`, each
  with its `cases`). `--junit FILE` writes a JUnit report. `--log` prints
  the server's log meanwhile.
- `--driver none` puts nothing into the copy. The module runs its tests
  itself (for example, from NWNX's start script) and calls `TestsDone()`.
- `--dir`, `--env`, `--preload`, `--nwnx`, `--no-nwnx`, and the
  arguments after `--` work as for `mg serve`. The tests run with the
  project's [NWNX](#nwnx), read from the module that you name (not from
  the copy). The command refuses your own NWN folder as `--dir`, before
  it writes anything there.

**Stop when the tests are finished.** The server cannot see what a test
has queued. Thus, a test must say when it has made its last assertion.
Call `TestFinished()` at the end of `main()`. For each part that asserts
later (for example, each walker that you send off), call `TestPending()`
in `main()`, and call `TestFinished()` when that part has made its last
assertion:

```c
#include "mg_test"
void Arrive()
{
    Assert(GetArea(OBJECT_SELF) == GetObjectByTag("INN"), "the walker arrives");
    TestFinished();
}
void main()
{
    TestPending();
    DelayCommand(30.0, Arrive());
    TestFinished();
}
```

A test is finished when its `main()` has returned and it has called
`TestFinished()` once, and once more for each `TestPending()`. When each
test is finished, the run stops. It does not wait for `--settle`. A test
that does not call `TestFinished()` is waited for until `--settle` runs
out, as before, so that no late assertion is lost. A part that is pending
when `--settle` runs out fails its test (the case `TestFinished()`). An
assertion that a test makes after it is finished fails, because the run
may have stopped before it. A module with its own older `mg_test.nss`
keeps the full wait.

What the include writes to the log is its format 3 (`MG_TEST_FORMAT`):
`MG_TEST PASS name` and `MG_TEST FAIL name :: detail`. An assertion can
be made after the `main()` of its test has returned, in a `DelayCommand`,
or in an `AssignCommand` inside one. Such an assertion names its test
first: `MG_TEST FAIL [test_name] name :: detail`. The server still runs
it as the test that queued it. The result reports it under that test,
after other tests have run (in `--json`, the case has
`"delayed": true`). `Describe()` holds only for the test that called it,
also for the delayed assertions of that test. Format 3 adds
`MG_TEST PENDING test_name` and `MG_TEST FINISHED test_name`. Under `--driver none`, the
lines name no test, as in format 1. What is asserted while no test runs
goes under "(outside a test)".

## The machine's locks (`mg lock`)

`mg lock` runs a command while it holds one of the locks that Moonglow's
tests, its scripts, and other tools on the machine take turns by. The
full protocol is in the source tree's `docs/locks.md`:

```sh
mg lock hold quiet -- ./measure.sh        # the machine to itself: a timing run
mg lock share quiet -- ./build-all.sh     # an ordinary heavy run
mg lock hold display -- ./drive-client.sh # the off-screen display
mg lock hold gpu -- ./render.sh           # one GPU slot
mg lock share --file ~/work/library.lock --name library -- ./render.sh
```

- **`hold quiet`** waits for the other heavy runs to end, and keeps new
  ones out while its command runs. **`share quiet`** runs beside the
  others, and waits while a quiet run holds the machine.
- **`hold display`** takes the off-screen display that the game client
  and Aurora are driven on. It shares the quiet lock first.
- **`hold gpu`** shares the quiet lock, then reserves one GPU slot for
  the command. The default is four slots. Set `MG_TEST_GPUS` to the same
  positive number for every run to change the limit. A nested `hold gpu`
  uses the same slot. Run one GPU job at a time inside it. If you need
  the display, take it first. If the slot files are unavailable, the
  command does not start.
- **`--file PATH --name NAME`** takes any lock file, shared or alone. The
  name gives its place in the order that the locks are taken in: quiet,
  display, rules, plugin, library, gpu. A name of your own needs
  `--after` one of those. The command refuses a lock under a later one,
  and it never makes a shared lock a held one. Take the earlier lock
  outside.
- **Another program's lock file** is only read. The command writes
  nothing into it, and does not make it. `--holder-line` writes who holds
  it (`PID 1234, started 09:12:05, ...`) into a file of your own.
- **Waiting.** `mg lock` waits while the lock is held, and says who holds
  it on standard error. It waits up to `MOONGLOW_LOCK_WAIT` seconds (30
  minutes by default). `--wait SECONDS` sets the wait for this run, and 0
  refuses at once. After the wait, it runs nothing and exits with
  status 2.
- **What the command is told.** The command is told what is held
  (`MOONGLOW_LOCKS_HELD`). So a `mg lock` or a test run inside it does
  not wait for its own parent.
- **How long the lock lasts.** On Linux and macOS, the lock lasts as long
  as the command and any child that keeps the lock descriptors open.
  On Windows, `mg lock` holds the locks until the command exits.
  The command's exit status is the exit status of `mg lock`.

## Following a project as you edit

`mg watch PROJECT` follows a module kept as files (a nasher project or a
module folder). It takes up each change as you save it:

| What changed | What happens |
| --- | --- |
| A script | The command compiles the script and the scripts that include it, and puts the compiled scripts into the development folder. |
| A blueprint (`ut*`) or a conversation | The command puts it into the development folder as it is. |
| Anything else (a 2DA, an area, `module.ifo`), or a file taken away | The command builds the module again. With `--serve`, it starts the server again on the module. |
| The project's own talk table (its `<name>.tlk.json` or `.csv`) | The same. When the server starts again, it has the table made again from this file. |

A running server takes up what is in its `development` folder at the
next use, without a restart: the next time the script runs, or the next
creature made from the blueprint. It reads 2DAs, areas, and the module's
own settings only at its start.

- `--dev-dir FOLDER` is the development folder to write into. Moonglow
  keeps a list there (`.mg-watch`) of what it wrote. It takes those files
  away again when the module is built again, because the module then has
  them. It leaves your files in the folder alone.
- The command reads the project once, at the start. After that, the
  system says which files changed. Where the system cannot (for example,
  on a network share), the command looks at the times and sizes of the
  files a few times a second. The command reads only those files again,
  as the window reads files changed outside Moonglow. It reads the whole
  project again only where that settles something: `nasher.cfg` changed,
  an area was added or taken away, or `module.ifo` changed. (Its area list
  is filled as nasher fills it.)
- `--target NAME` follows that target of a nasher project, as
  `mg build --target` builds it. The default is the target that packs a
  module.
- `--mod FILE` builds the module to a file, at the start and after every
  change, with every script compiled.
- `--test` runs the module's tests (its `test_*` scripts) as
  [`mg test`](#testing-scripts-in-the-server) runs them, in a server of
  their own on a copy. It runs them at the start, and again after each
  change taken up, and prints their results (a `tested` event with
  `--json`, with the fields of `mg test`). The tests compile with
  Moonglow's `mg_test` if the module has none of its own. A change that
  does not compile runs no tests. `--test-filter TEXT` runs only the
  tests with that text in their name, as `mg test --filter` does. With
  `--serve`, the tests have their server, and the module served has its
  own, apart. Ctrl+C during a test run stops the tests' server and ends
  the command, as Ctrl+C does at all other times.
- `--ndb` also makes the debug file (`.ndb`) of each compiled script, for
  the game's script debugger. The command puts the debug file beside the
  compiled script, and builds it into the module.
- `--serve` also runs the module in the server, as `mg serve` does, on a
  scratch user directory. By default, `--serve` uses the same `runs/serve`
  folders as `mg serve`, and `--test` uses `runs/test` as `mg test` does.
  The served module's `development` folder is the folder that the
  command writes into. This is a folder of its own, not a link to yours.
  With `--dev-dir` in another place, the server has the link to yours, as
  `mg serve` gives it, and no link with `--no-development`. `--dir`,
  `--port`, `--player-password`, `--dm-password`, `--admin-password`,
  `--env`, `--preload`, and the arguments after `--` work as for
  `mg serve`. What you type works as for `mg serve` too. The command
  refuses your own NWN folder as `--dir`, before it writes anything
  there. The passwords that you do not give are random. The command
  prints the player and DM passwords when the server starts (a
  `passwords` event with `--json`), as `mg serve` prints them. When the
  server starts again, it keeps its port and its passwords: a DM who has
  joined keeps the password that they have. The command refuses these
  options without `--serve`.
- The command says which script does not compile, with its line, and
  puts out nothing for it: the server keeps the one that it has. The
  command says a warning of the compiles once, with how many scripts met
  it (`warnings` in the JSON). An example is a function's return type
  declared one way and defined another, as `mg compile` says it.
- `--json` prints each of these as a line of JSON (`watching`, `synced`,
  `rebuilt`, `tested`, and with `--serve` the server's events).

## Strings by name

A project that makes its rules from data needs talk-table numbers that
never change. A number saved in a character or an item must not come to
mean another text. `mg tlk-alloc TABLE.tlk --from NAMES.toml` writes a
custom talk table from strings kept by name:

```toml
[feat.cleave]
name = "Great Cleave"
desc = "A follow-up attack after a kill."

[voice]
greeting = { text = "Well met.", sound = "vs_greet", sound_length = 1.2 }
farewell = { text = "Farewell, sir.", feminine = "Farewell, my lady." }
```

- A key is its groups and its name, with dots (`feat.cleave.name`). The
  names file is `.toml` or `.json`. New keys take their lines in the
  order that the file has them.
- **Feminine text:** the game shows a female character the line of the
  feminine table (`TABLEf.tlk`). If there is a feminine table, a key's
  line there is its text, or its `feminine` text if it has one. A key
  with a `feminine` text makes the feminine table beside the table, if
  there is none yet.
- **The map** (`NAMES.strrefs.json`, or `--map FILE`) says which line of
  the table each key has. Keep it with the project. A new key gets the
  next line that was never anyone's line. The command starts from
  `--start`, and passes over lines of the table that have someone else's
  text. A key that you take away keeps its line reserved, and gets it
  back if you name it again. Its line keeps its last text in the table.
  So a number saved in a character or an item still shows what it said,
  not an empty line.
- `--constants FILE.nss` writes the keys as constants with the game's
  numbers (`const int STRREF_FEAT_CLEAVE_NAME = 16777217;`). `--prefix`
  changes `STRREF_`. `--constants FILE.json` writes them as JSON.
- `--check` writes nothing, and fails unless the table, the map, and the
  constants are as the command would write them. With it, a build can
  refuse a names file that was changed and not run. `--against
  OLDER.json` fails if a key has another line than in an older map (the
  map of the main branch).
- **The project's lines for typed text** (`[talk] lines` and
  `[talk.builders]` of its `moonglow.toml`: [Text typed into the talk
  table](03-modules.md#text-typed-into-the-talk-table)): new keys pass
  over these lines, so a key and a text typed in the window never share a
  line. The project is the one whose `moonglow.toml` is in the folder of
  the names file or in a folder above it, or the project of
  `--project DIR`. `--json` lists the lines passed over (`typed_lines`).
  A key that has a line already keeps it.

## JSON output

With `--json`, every command prints one JSON object on standard output
and nothing on standard error. This is for scripts, build pipelines, and
tools, including the tools of an AI assistant:
- **The result:** the command's result, as fields. `mg find` gives a
  `found` list (each with `kind`, `type`, `resref`, `tag`, `name`, and
  for placed objects `area`, `index`, and `position`). `mg verify` gives
  its `errors`, `warnings`, `missing`, `findings`, and `unused`. An unused
  resource has its `resource`, its files' `names`, and `files`. For a
  script, `files` is `both`, `compiled`, or `source`, and for other
  resources it is null. A finding's `fix` is null, or the fix that the
  finding offers: its `label` and its `command`, an edit file that
  `mg apply` takes. With `--fix`, `fixes` lists those `made` and those
  `refused`. `mg plugin test` gives its `tests` (each with `file`,
  `name`, `passed`, `problems`, and `notes`), `passed`, `failed`, and
  `noted` (how many passed with notes). `mg refs` gives its `uses`,
  `script_strings`, `tables` (each with `table` and `at`), and `marked`.
  `mg used` gives its `scripts`, `conversations`, `blueprints`, and
  `file`. `mg compile` gives its `scripts` (how many were compiled),
  `unchanged` (how many were passed over), `failed`, `errors` (each with
  `script`, `line`, and `message`), and `warnings`. It gives each warning
  once, however many scripts met it, with `script`, `line`, `message`,
  and `scripts` (how many). One warning is a function's return type
  declared one way and defined another, as in the base game's
  `x2_inc_cutscene`, which compiles as in Aurora. Another is an
  include's own `main` that Aurora compiles in place of the script's. See
  [Scripts](07-scripts.md). The other commands give their results in the
  same way.
- **Notes:** warnings and summaries, which otherwise go to standard
  error, are in `notes`.
- **Errors:** a command that fails prints `{"error": "…"}` and exits with
  an error. `mg verify` prints its result, and exits with an error if it
  found errors.
- **What does not change:** `mg gff` prints the GFF's JSON as it does
  without `--json` (the same values, with its floats in serde's
  notation), and nothing else. Its notes go to standard error in both
  cases, so that what it printed reads back as the GFF. `mg cat` gives
  the resource's `text`, or its bytes as `hex`. `mg lsp` speaks JSON
  already, and refuses `--json`.

```text
mg --json verify mymodule.mod | jq '.findings[] | select(.severity == "error")'
```

## nasher projects

| Command | Does |
| --- | --- |
| `mg init MODULE DIR` | Puts a module into a nasher project in `DIR`. Its resources become source files, with a `nasher.cfg` like the one that `nasher init` writes. |
| `mg update-project MODULE [DIR] [--base PACKED]` | Takes a module or a hak saved in another editor (Aurora) back into its nasher project, as `nasher unpack --removeDeleted` does. For a hak, `DIR` can be left out: the command then uses the source that `[haks]` links the hak to, in the `moonglow.toml` of the current folder or of the nearest folder above it ([A hak's source](03-modules.md#a-haks-source)). The command writes only the files whose contents changed. New resources go where the rules of `nasher.cfg` put them. The command deletes the files of resources that the module no longer has. `--target` picks the target. By default, the target is the one whose file has the name of MODULE (for a module where no target has that name, the target that packs a module). `--base` gives the module as it was packed for the editor. With it, the command takes only what the editor changed (added, changed, or deleted), and it keeps files changed in the project since then (a script edited, a pull). Without it, the project becomes the module. The command never takes compiled scripts (`.ncs`, `.ndb`). The compiled scripts that the project keeps among its sources stay. After ALFA's fork. |
| `mg build DIR` | Compiles the project's scripts and packs the module, as `nasher pack` does (`--target`, `-o OUT`). It compiles the scripts changed since they were last compiled, as `mg compile` does. A project keeps no compiled scripts, so that is all of them, unless it keeps some among its sources. `--ndb` also makes the debug file (`.ndb`) of each script, packed with it. `--no-compile` packs without compiling (see below). If a `--target` packs a talk table (a `.tlk`), the command makes it from its `<name>.tlk.json` byte for byte, as nasher has `nwn_tlk` make it. If the project file says `[pack] compile_models = true` ([Modules](03-modules.md#the-project-file-moonglowtoml)), the models kept as text go in compiled. The command compiles each model against its supermodel from the project, its haks, or the game. It names the models that it cannot compile. |
| `mg merge-claims BASE OURS THEIRS` | Merges two copies of a project's [claims table](03-modules.md#claimed-areas), both made from BASE, area by area. It writes the merge over OURS. `-o FILE` writes it in another place. The command takes what one side changed of an area's row. It keeps the new areas of both sides: theirs after ours, numbered on. An area that both sides changed, each in its own way, is a conflict. A conflict fails and writes nothing, unless you give `--prefer ours` or `--prefer theirs`. Git runs this command as its merge driver: see [Merging in git](03-modules.md#merging-in-git). |
| `mg merge-gff BASE OURS THEIRS` | Merges two copies of a GFF resource (an area, `module.ifo`, a blueprint), both made from BASE. Each copy can be a GFF, or nasher's JSON or NWNT of one. The command writes the merge over OURS. `-o FILE` writes it in another place. `--project DIR` names the nasher project whose float places and codepage the text is written with, if the project is not above the file. Placed objects merge by object. The area list merges as a union. Variables merge by name and type, inventories by item, and localized strings by language. A list's order merges in sequence. In a conversation, the command keeps our line numbers and numbers their additions after ours. It checks original lines by parent, full text and speaker even when the line counts agree. Text-only edits can merge by number when the links and other line fields stay the same. Reusing another original line's complete text and speaker can signal a move across branches. Replacing a line in place with new wording can be indistinguishable from rewriting it, so check its translations. If it succeeds, both sides’ additions stay even with `--prefer`. A `/(lines)` conflict takes one side’s lines and links together. Two different changes to one value are a conflict. On a conflict, the command fails, names each conflict by its path, and leaves OURS as it was, unless you give `--prefer ours` or `--prefer theirs`. It also writes the edits that make OURS the merge, for `mg apply`, beside the file (the file of `--path`, or else OURS). This file is `NAME.conflicts`. It holds what merged, and then their side of each conflict. The `note` of each edit says which of these it is (`conflict_file` in the JSON, and the `edits` of each conflict). Git runs this command as its merge driver: see [Merging in git](03-modules.md#merging-in-git). |

`mg build` fails if a script does not compile, which suits a build
pipeline:
- `--keep-going` packs the module anyway.
- `--target` picks another target from `nasher.cfg`.
- `-o` writes the module to a place other than the target's file.
- `--no-compile` packs the sources as they are, as `nasher pack
  --noCompile` does. The command compiles no script, and no game
  installation is necessary. The compiled scripts that the project keeps
  among its sources go in as they are. One warning counts the scripts
  that go in without a compiled script ("warning: 3 scripts go in
  without a compiled script"). Models kept as text go in as text. This
  option suits a pipeline whose module is compiled in another place, or
  a machine without the game. You cannot use it with `--keep-going` or
  `--ndb`.

`mg build` needs the game for `nwscript.nss` and the includes (`--root`
or `NWN_ROOT`), except with `--no-compile`.

## NWScript in other editors

`mg lsp` is an NWScript language server. It gives VS Code, Neovim, Emacs,
Helix, and other editors that speak the Language Server Protocol the
same help as Moonglow's script editor gives:
- errors as you type, from the game's own compiler;
- go to definition, find references, and rename (across the workspace);
- hover (a declaration and its comment);
- completion;
- the outline of each script.

The server searches for scripts in this order.

1. Files open in the editor.
2. The `.nss` files under the workspace folder the editor gives
   `mg lsp`, including a nasher project's `src` folder. The search skips
   subfolders named `target` and those whose names start with a dot.
3. The game's scripts.

It finds the game as `mg` does (`--root`, `NWN_ROOT`, or Steam's
folder). Without the game, it still works, but without `nwscript.nss` or
the game's includes. Definitions in game scripts open read-only copies,
which it keeps in your cache folder.

It reads scripts in the codepage that the game reads their text in. That
is the codepage that your user folder's `settings.tml` gives the game:
its codepage, or else the codepage of its language (Windows-1250 for
Polish). If there is none, it is Windows-1252. `mg lsp --codepage
cp1250` names the codepage. `mg lsp --module PATH` reads the scripts by
that module's own `encoding.2da` table (in its haks), if the module has
one. The files open in your editor come as the editor read them: set the
editor to the same codepage for `.nss` files.

To use it, tell your editor to run `mg lsp` for `.nss` files:
- **Neovim** (0.11):

  ```lua
  vim.lsp.config('nwscript', { cmd = { 'mg', 'lsp' }, filetypes = { 'nwscript' }, root_markers = { 'nasher.cfg', '.git' } })
  vim.filetype.add({ extension = { nss = 'nwscript' } })
  vim.lsp.enable('nwscript')
  ```

- **Helix** (`languages.toml`):

  ```toml
  [language-server.mg]
  command = "mg"
  args = ["lsp"]

  [[language]]
  name = "nwscript"
  scope = "source.nwscript"
  file-types = ["nss"]
  language-servers = ["mg"]
  ```

  If your nasher project is inside a larger repository, Helix can use
  the entire repository as the workspace. To search only the project,
  add `roots = ["nasher.cfg"]` under `[[language]]`.

- **VS Code**: use an extension that starts a language server for a file
  type, for example a generic "LSP client" extension. In it, set the
  command for `.nss` to `mg lsp`.

