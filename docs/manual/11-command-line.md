---
type: Manual Page
title: Command-line tools
description: How to use mg for files, game resources, modules, the server, locks, and editors.
tags: [manual, command-line, mg]
generated: { by: claude-code/claude-sonnet-5-6, at: 2026-12-22T05:37:29Z }
sources:
  - { id: plugin-list, resource: apps/mg/src/plugins.rs }
  - { id: server, resource: "crates/mg-serve/src/lib.rs, crates/mg-serve/src/window.rs, apps/mg/src/serve.rs" }
  - { id: gpu, resource: "apps/mg/src/lock.rs, crates/mg-lock/src/slots.rs, docs/locks.md" }
  - { id: conversation-merge, resource: "crates/mg-module/src/merge/align.rs, apps/mg/tests/merge_gff.rs" }
  - { id: lsp, resource: "apps/mg/src/lsp.rs, Server::scan and initialize" }
  - { id: editors, resource: "Linux editor checks with mg 5.32.0, Neovim 0.11.5 and 0.13.0, Helix 25.07.1, December 18, 2026" }
---

# Command-line tools

`mg` is Moonglow's command-line tool. It does the terminal work that
scripts and build pipelines need: archives, GFF files, the game's
resources, and building modules. Every Moonglow package includes it:

| Package | Running `mg` |
| --- | --- |
| AppImage | Make a link named `mg` to the AppImage. Started through this link, it runs `mg` and not the GUI: `ln -s ~/Applications/Moonglow-*.AppImage ~/.local/bin/mg` |
| Flatpak | Run `flatpak run --command=mg io.github.moonglow_toolset.Moonglow …` |
| Windows | Run `mg.exe` in the installation folder. For an installation for your user only, this folder is `%LOCALAPPDATA%\Programs\Moonglow Toolset`. |
| macOS | Run `/Applications/Moonglow Toolset.app/Contents/MacOS/mg` |

```text
mg [--root GAME] [--user-dir DIR | --no-user-dir] [--userpatch] [--workshop] [--no-aliases] [--json] COMMAND ...
```

These options apply to all commands:

- `--root` is the game's folder. The default is `$NWN_ROOT`, or else
  Steam's game folder.
- `--user-dir` is the user folder. The default is `$NWN_HOME`, or else
  the platform's user folder.
- `--no-user-dir` reads the game alone.
- `--userpatch` reads the haks that the user folder's `userpatch.ini`
  names.
- `--workshop` reads your subscribed Steam Workshop items.
- `--userpatch` and `--workshop` are off unless you give them. They read
  this content as the game does, and as the window does with the Game
  Content switches of Options › Folders. See
  [Options](10-options.md#game-content).
- `--no-aliases` ignores the folder aliases in the user folder's
  `nwn.ini`. The command then reads the user folder's own `hak/`, `tlk/`,
  and other folders, as the switch in Options › Folders does.
- `--json` prints the result as JSON (see below).

`mg COMMAND --help` describes each command.

## Archives and files

| Command | Does |
| --- | --- |
| `mg tileset-palette SET [-o OUT]` | Makes a tileset's palette (`<tileset>palstd.itp`) from its `.set` file. The palette holds the groups and features (in a folder, a terrain), the terrains, and the crossers. |
| `mg ls ARCHIVE` | Lists a `.mod`, `.hak`, `.erf`, `.nwm`, or `.sav` file, with each resource's size and name. With `--json`, the result has `resources`, each with `name` and `size`. `--sha256` adds each resource's SHA-256 (`sha256`), so it reads the full archive. A 1.5 GB hak takes less than one second on a processor with SHA instructions, and about three seconds without them. |
| `mg unpack ARCHIVE OUT` | Unpacks the archive into the folder `OUT`. |
| `mg pack DIR ARCHIVE` | Packs a folder into an archive. The extension sets the archive type. An existing archive is replaced only when the new one is complete. An archive inside the packed folder is not put into itself, and a note says so. The command warns if files would start past 2 GiB, because the game stops reading there. `--compile-models` compiles text models (ASCII `.mdl`) as they go in, each against its supermodel from the folder or the game. A supermodel from the game needs the game, found as the other commands find it. A model goes in as text, and the command names it, if it does not compile, if it has errors that `mg verify` would name, or if its supermodel is not found. |
| `mg model compile IN.mdl OUT.mdl` | Compiles one text model into the binary model that the game loads. The result is the same as the game's own compiler makes. The command looks for the supermodel beside the model first, then in the game. The model's nodes take their part numbers from the supermodel. It looks for the materials (`.mtr`) that the meshes name in the same way. It prints the compiler's notes by line, which say what the compiler left out or made up. One note is a node with no `parent` line. The game leaves such a node and the nodes under it out of the model. |
| `mg model decompile IN.mdl OUT.mdl` | Writes a binary model as the text that it compiles from. `mg cat --text` does the same for a game resource. A body part's skin can be compiled against the skeleton of the creature that wears it (Beamdog's HD bodies). The command then takes the bone names from that skeleton (`pmh0` for `pmh0_neck001`), found beside the model or in the game. Without the skeleton, the bones stay unnamed, and the text says so. |
| `mg model info MODEL` | Shows a model's facts. MODEL is a file (text or compiled) or a name from the load order (`plc_a01`). `--module` and `--hak` work as for `mg cat`. The facts are: the classification (`effect`, `tile`, `character`, `door`, or `other`, which is byte 0 and also what a text with no `classification` line or an unknown word such as `gui` or `item` gives). The nodes, by kind. The faces (`faces` counts the triangles of every mesh, and `faces_rendered` those of the meshes that the game draws, with `render` on and not the `aabb` of a walkmesh). The vertices. Faces and vertices are counted as the game's compiler makes them from a text. As in the game, a face with two corners on one vertex after vertices are merged is left out and counted in `faces_left_out` (0 for a compiled model). If the reader passed over something in a text, such as faces past its vertices, the command says so with its line (`notes` with `--json`). The box that the drawn meshes fill, `bounds`, with `min` and `max` in the model's space at rest. Each node is placed by the positions, orientations, and scales of its parents, and a skin is at its bind pose, as its vertices lie. The box leaves out emitter particles, lights, walkmeshes, and meshes that are not drawn. `bounds` is `null` for a model that draws no mesh. The skins, with the bones that their weights move and their triangles (`skins`, each with `node`, `bones`, and `faces`). The top-level `bones` lists each bone of all the skins once. The textures of the meshes, emitters, and flares. The materials. The supermodel (`null` for none). The model's own animations, each with `length`, `transtime`, and the number of `events`, but not those from its supermodel. `--json` is for scripts. A model's text and its compiled form give the same facts, except `faces_left_out` and the notes. |
| `mg texture convert TEXTURE… (-o FILE \| --to FOLDER)` | Converts textures between TGA, PNG, and DDS. A texture is a file (`.dds`, `.tga`, `.png`) or a name in the load order. `c_wolf.tga` is that file. `c_wolf` is the texture that the game draws. The game takes a DDS over a TGA, but it takes the TGA of a texture whose TXI has the rippling procedure (`proceduretype arturo`, not shiny water). `--module` and `--hak` work as for `mg cat`, and `--list FILE` gives more textures. `-o FILE` writes one texture, typed by its extension. `--to FOLDER` writes many, each by name, `--as dds` (the default), `tga`, or `png`. A DDS uses BioWare's format, like the game's own. `--standard` writes the `DDS ` header that other programs read. The game reads both. A DDS is DXT5 if any texel is less than opaque, and DXT1 otherwise, unless `--format dxt1` or `dxt5` chooses. DXT1 for a picture with alpha keeps the alpha in one bit, which the game draws black. A DDS has every mip level down to 1×1. `--no-mipmaps` writes only the largest level, and the client then reads past it, which gives noise at a distance. A DDS that keeps its format and size is copied, not encoded again, and gets the levels that it lacks. A DXT1 in BioWare's header is read as opaque, as its header says and as the game draws it (its one-bit texels black). A standard DXT1 keeps its bit (the cut-outs of NWN2). ATI1 and ATI2 (one or two channels: normal and height maps) are only copied, into a standard DDS at their own size. `--pow2` makes each side the nearest power of two. `--max-size N` makes the larger side N or less and keeps the shape. With `--pow2`, it halves both sides until the texture fits. `--bleed` fills the color of hidden texels (alpha 0) from the visible texels around them, and `--bleed=ALPHA` does this for texels under ALPHA. Then filtering and mip levels do not bring what was under a cut-out into its edge. Rows keep the game's order. A PNG is turned over on read and write, so it shows the right way up. With `--json`, the result has `files`, each with `input`, `from` (the file or the layer), `output`, `type`, `container` (`bioware`, `standard`, or `null` for TGA and PNG), `format` (`dxt1`, `dxt5`, `rgb8`, `rgba8`…), `width`, `height`, `mips`, `has_alpha` (a written texel is less than opaque), `reencoded`, `size`, and `source` (the input's `type`, `format`, size, and `mips`). It also has `failed`, each with `input` and `error`. Existing files are written over only with `--force`. Two textures to one file are refused before anything is written. `--dry-run` writes nothing. If a texture cannot be read or converted, the run fails after the others are written. |
| `mg texture info TEXTURE…` | Shows the facts of each texture, as many as you give. A texture is a file or a load order name, as for `mg texture convert`, and `--list FILE` gives more. The facts are: size, type (`dds`, `tga`, `png`, `plt`), DDS header (`container`: `bioware`, `standard`) and the alpha mean in BioWare's header, format (`dxt1`, `dxt5`…, `rgb8`, `rgba8`, `gray8`, or for a PNG its color type and depth, `rgba8`, `graya16`…), mip levels, whether the format holds alpha (`has_alpha`), how the largest level's texels use alpha (`alpha`: `opaque`, `binary` for only clear and opaque as a cut-out, or `blended`), a PLT's layers (`layers`: `skin`, `hair`, `metal1`… `tattoo2`), and the file's `size`. `--headers` does not read the texels' alpha (`alpha` is null) and does not unpack a PNG. An unreadable texture is reported (`failed` in `--json`), and the run fails. The 4,938 textures of the game's creatures and trees take about one second. |
| `mg texture plt-split PLT… --to FOLDER` | Splits each PLT into two grayscale PNGs, for scripts and paint programs. A PLT is a file or a load order name (`pmh0_chest001`). `NAME.shade.png` holds each texel's shade, which is the column of its layer's palette that draws it. `NAME.layers.png` holds each texel's layer as its value: 0 skin, 1 hair, 2 and 3 metal, 4 and 5 cloth, 6 and 7 leather, 8 and 9 tattoo. Both PNGs are the right way up. With `--json`, the result has `files`, each with `shades`, `layers`, the size, and `layers_used`. `--force` and `--dry-run` work as for `mg texture convert`. |
| `mg texture plt-join SHADES.png LAYERS.png -o OUT.plt` | Joins the two PNGs back into a PLT with the same bytes as the original. The header has a word that nwn.wiki calls unused, which is 10 in most of the game's files. The layers PNG keeps it in its text. Both PNGs must be one size, every texel gray, and each layer 0 to 9, or nothing is written. An existing file is written over only with `--force`. |
| `mg gff INPUT [-o OUTPUT] [--module PATH] [--names]` | Converts GFF to JSON, or JSON back to GFF. The JSON is the format of neverwinter.nim and nasher, written as `nwn_gff -p` writes it, including its notation of floats (`0.0000002499999993688107`, not `2.499999993688107e-7`), its string escapes, and the fields in the file's order. The text is in Windows-1252, or uses the `encoding.2da` table of the module that you give (in its haks). `--names` names what a field's number stands for, as the raw fields view does ([The main window](02-main-window.md)), from the game's 2DAs. Examples are `"row": "Human"` beside a race's `"value"`, an item property's subtype and value (by the tables that its other fields name), a conversation line's animation, a talk-table string, a faction (by the module's factions, with `--module`), and `"__row"` on each creature skill and store page. JSON with these names reads back the same as JSON without them. |

## The game's resources

| Command | Does |
| --- | --- |
| `mg which NAME.EXT` | Shows where a resource comes from in the load order. It gives the layer that the game reads it from, then each layer whose copy that one overrides ("hak:low (overridden by hak:top)"). `--module MODULE` adds the module and its haks to the load order. `--hak PATH` adds your own ([below](#haks-and-folders-of-your-own)). |
| `mg cat NAME.EXT` | Prints a resource to standard output. `--text` prints a compiled model (`.mdl`) as the text that it compiles from. `--module` and `--hak` work as for `mg which`. |
| `mg cat NAME.EXT… --to FOLDER` | Writes many resources into a folder by name, each from where the game reads it. It opens every archive once, so thousands of resources take one or two seconds, compared with about a tenth of a second each for one `mg` run per resource. `--list FILE` gives more names, one per line (`-` is standard input). Blank lines and lines that begin with `#` are skipped, and each name is taken once. The command prints each resource's layer, size, and SHA-256. With `--json`, the result has `resources`, each with `resource`, `found`, `layer`, `file`, `size`, and `sha256`, or with `found: false` and `why`. It also has `missing`. A name that is found nowhere or is not a resource name is reported, and the run fails after the others are written. `--dry-run` says the same and writes nothing. Existing files are written over only with `--force`. `--text` writes compiled models as text. |
| `mg layers` | Shows the load order's layers and their sizes. |
| `mg tlk STRREF…` | Shows talk-table strings by number. |
| `mg tlk-export TABLE.tlk OUT [--module MODULE]` | Writes a talk table as JSON (as neverwinter.nim's `nwn_tlk` writes it) or CSV, by the extension of `OUT` (`.json`, `.csv`). If `TABLEf.tlk` is beside the table, the CSV also has this feminine table's text. The JSON holds one table, as `nwn_tlk`'s does, so export `TABLEf.tlk` separately. CSV StrRefs are those of a custom table, as a module's files name its lines (16777216 and up, so line 131 is 16777347). `--base` numbers the lines from 0, as those of the game's `dialog.tlk`. `--module` reads the text by the module's `encoding.2da` (in its haks), if it has one. A damaged table or another tool's table can have an infinite sound length. The JSON then has `"soundLen":"inf"`, as `nwn_tlk` writes it, and the CSV has `inf`. `mg tlk-import` reads both formats. |
| `mg tlk-import TABLE.tlk FILE [--language CODE] [--module MODULE]` | Reads a `.json` or `.csv` file of lines into a talk table and saves it, making the table if needed. Only the lines in the file are set, and the others stay. `--dry-run` says what would change. A table with no changed line is not written again. With `--json`, `saved` says whether it was written. A new table is in the `--language` language (`en`, `fr`, `de`, `it`, `es`, `pl`), or else the JSON's own `language`, or else English. Its text uses that language's codepage (Windows-1250 for Polish). `--module` writes the text by the module's `encoding.2da` (in its haks), if it has one. |
| `mg 2da-check FOLDER` | Checks your own tables against their descriptions. It checks every `name.2da` under the folder with a `name.2da.toml` beside it. A description can give a number's range, a list or flags (which can come from a script's constants), a row of another table, or a required cell ([what a description says](03-modules.md#a-tables-description)). The command prints each wrong cell with its row and the reason. It fails if any cell is wrong, so a build can run it. `mg 2da-check TABLE.2da` checks one table, using its own description or its family's. For your `spells.2da` or `baseitems.2da` with no description, it uses Moonglow's description of the game's table. It finds the scripts and tables that a description names in the folder, or else in the game. For one table, it looks in its repository or nasher project, or in `--beside FOLDER`. The custom strings (16777216 and on) of a `strref` column are checked against the talk table that `--tlk FILE` names (a `.tlk`, or a nasher project's `.tlk.json`), or else the folder's own talk table. With neither, they are not looked up, and the command says so. No game installation is necessary. |
| `mg 2da-set TABLE.2da COLUMN=VALUE… (--row N \| --where COLUMN=VALUE \| --append)` | Sets cells of a 2DA file and saves it as laid out, as the 2DA editor does. The layout includes whether columns are in line, their widths, row labels, tabs, and line ends. The cells go in one row: `--row N` is the row of that number, `--where` is the one row whose column has that value (`--where Label=Sword`), and `--append` adds a row at the end, numbered after the last, with its other cells empty. No match or several matches for `--where` is an error that names them. A value with a space is written in quotes. `COLUMN=` or `COLUMN=****` empties a cell. A missing column or row, or a value that a cell cannot hold (a double quote, a line break), is refused, and nothing is written. `-o FILE` writes to that file instead of `TABLE.2da`. `--dry-run` says what would change. With `--json`, the result has `row`, `appended`, `cells` (each with `column`, `from`, and `to`), and `written`. |
| `mg 2da-diff A.2da B.2da` | Shows how two tables differ, by row number and column name, without comparing layout, case, or column order. It shows the columns and rows added and removed, and each different cell. `--edits FILE` writes an edit file for `mg apply` that sets the table in a module to B. |
| `mg 2da-diff A.2da B.2da --base BASE.2da -o MERGED.2da` | Merges two tables that were both made from BASE, taking what either changed. A cell that both changed to different values is a conflict, as are two different rows added under one number. On a conflict, the command fails and writes nothing, unless `--prefer a` or `--prefer b` says which table to take. `--edits FILE` writes the merged table as an edit file. |
| `mg tlk-diff A.tlk B.tlk [--base BASE.tlk -o MERGED.tlk]` | Does the same for talk tables, by line. `--lines FILE.json` writes the differing lines as a file for `mg tlk-import`. |
| `mg tlk-alloc TABLE.tlk --from NAMES.toml` | Writes a custom talk table from strings kept by name. See [Strings by name](#strings-by-name). |

### Haks and folders of your own

`mg which`, `mg cat`, and `mg model-files` accept `--hak PATH` any number
of times. Each adds one of these to the load order:

- a hak, ERF, or module (`.hak`, `.erf`, `.mod`)
- a folder of loose files. Only the files directly in the folder are read,
  not those in its subfolders.

Earlier ones win over later ones. All of them win over every hak (the
game's, the user folder's, and those of a `--module`) but are under the
portraits folders and the user folder's `development/`. `--no-user-dir`
leaves out the user folder's folders. The command names each layer by its
kind and the path as you gave it: `hak:build/hak/top.hak`,
`folder:assets/models`.

## Modules

| Command | Does |
| --- | --- |
| `mg info MODULE` | Shows the module's name, tag, entry area, areas, haks, talk table, game version, and resources by type. The areas are those in its area list, which are the ones that the game loads. It warns of an ARE that the list leaves out (`unlisted_areas` in the JSON). |
| `mg find MODULE` | Finds blueprints and objects placed in the areas. These options narrow the search (`--type` and `--where` can be repeated): `--type utc,utp`. `--tag`, where `*` matches any run of characters. `--name`, words in the name as the module tree shows it (the talk table's string if the object has no name of its own, or the name in another language if it has no English name). `--resref` (the blueprint of a placed object). `--area`. `--placed` or `--blueprints`. `--where Label=Value`, a field's value, with `*` as in tags. `Label` alone finds what has the field. A field that holds a row of a game table also takes the row's label or name, for each type that it is a row of (`--where Race=Human`). `Appearance=Chest` is a placeables.2da row for a placeable, and a doortypes.2da row for a door. If two rows have that name, the command says so, and you must give the number or label. `--palette-group GROUPING/GROUP` lists a group of a [palette grouping](03-modules.md#palette-groupings) instead (`Kind/Tables`, by the grouping's id or title). `Kind/Other` lists the blueprints of no group. Every project has the built-in [Source](05-blueprints.md#where-a-blueprint-comes-from-source) grouping: `Source:Game`, `Source:Haks`, `Source:Module`, and `Source:Override` (a colon or a slash). Each JSON blueprint has its `source`. `--palette-group` can be repeated, as the palette's [Filter](05-blueprints.md#only-some-groups-filter) chooses groups. Two groups of one grouping list the blueprints of both (`--palette-group Kind/Tables --palette-group Kind/Seats`). Groups of two groupings list the blueprints in both (`--palette-group Kind/Tables --palette-group Property/Large`). The JSON's `groups` names each group given. Listed blueprints come from the standard palettes (the game's and the haks') and the module's custom palettes that offer them. With no custom palette file, the command uses the one that Build's Palettes would make, as the palette shows. Each blueprint comes with its palette, Tag, name, and category. `--type`, `--name`, and `--resref` narrow this list. |
| `mg search MODULE` | Finds blueprints, placed objects (and the items that they hold), areas, and conversations by what they hold. All given conditions must be met (`--class fighter --feat "weapon focus (longsword)"`), or one with `--any`. `--not` before a condition leaves out what meets it (`--class fighter --not --feat alertness`), and also what holds it or is held by it. The conditions are: `--var NAME`, where `*` matches any run of characters (with `--var-type int` and `--value`). `--property TYPE` (with `--subtype`, `--value`, `--param`). `--class` (with `--levels N` or `MIN..MAX`). `--feat`. `--spell` (with `--spell-class CLASS`: known or memorized as that class). `--skill` (with `--min-rank N`). `--appearance ROW` (with `--of creature`, `placeable`, `door`, `generic-door`, `waypoint`, or `item`). `--script NAME`. Any field, by `--field LABEL` with `--int N`, `--number RANGE` (`5..10`, `0.5..`, a float), or `--text TEXT`. With `--regex`, names and texts are regular expressions (`--var '^tdod_(rent\|own)' --regex`). A row is its number or its name in the game's 2DAs and talk table, and in those of the module's haks (`--property "skill bonus" --subtype hide`). `--type uti,utc` and `--placed` or `--blueprints` narrow the search as in `mg find`. A found item blueprint is also found in the inventories of the blueprints that carry it. `--haks-and-game` also searches, read-only, the hak and game blueprints that the module lacks. Each such line ends with the layer it is read from (`key:nwn_base (read-only)`, or `"layer"` in JSON). |
| `mg verify MODULE [--unused]` | Finds missing resources and custom content problems. `--unused` also finds unused resources. Each script is listed once: `unused\tx.nss\tsource and compiled`, `compiled only (no source)`, or `source only (not compiled)`. What counts as used is as for Build Module's [Unused](09-build-and-test.md#what-counts-as-used). The command fails on errors, so a build pipeline stops. It first compiles a project's scripts in memory, as [Verify Module](09-build-and-test.md#verify-module) does. |
| `mg roundtrip MODULE [--keep COPY.mod]` | Checks that Moonglow keeps the module as it is. It saves a temporary copy without touching the module, reads it back, and compares every resource byte for byte. Then it writes every GFF and 2DA again and compares the fields and cells that it reads back, including fields that it has no name for. It lists the differences and fails if there are any. **Build › Round-Trip Check** does the same in the window. |
| `mg model-files WHAT FOLDER [--module MODULE] [--hak PATH…] [--all] [--force] [--dry-run]` | Writes into a folder the files that the game draws one of these with: a model (`plc_a08`), a blueprint (`chest.utp`, also `.utd`, `.uti`, `.utc`, and a waypoint's `.utw` for its flag), or an area (`tavern.are`). The files are models, walkmeshes, textures, and materials. They come from the module's haks, from `--hak` haks and folders ([as for `mg cat`](#haks-and-folders-of-your-own), with no module necessary), and from anywhere else they are. Each file is listed with its layer (`from` in `--json`). A blueprint comes with itself and its row of the table that chooses its look (`placeables.2da-row-312.txt`). An area comes with its `.are`, `.git`, tileset, tiles, skybox, and the models of what is placed in it. The game's own files are left out, unless all the files are the game's or you give `--all`. Existing files are written over only with `--force`. Anything that you name that is found nowhere is reported (`missing` in `--json`). |
| `mg vars MODULE [NAME]` | Shows the variables that the project describes (`variables.toml`, see [Modules](03-modules.md#described-variables)), each with its type, what it goes on, its values, and its help. Values come from a script's constants and a table's rows. `--on KIND` shows those for one kind of object (`placeable`, `area`, `module`…). It never shows one that only the scripts set (`runtime`). `--undescribed` instead shows the module's variables that no description names, on `KIND` and matching the glob `NAME`. For each, it shows its types, what it is on, where, and the description that it is near (another case, or a typo of a name that `undescribed` takes). This is available since Moonglow 2.13.0. With `--json`, these are in `not_described`, and each described variable also has its `default` and the field keys `bool`, `form`, `label`, `tag`, and `resref`. |
| `mg claims PROJECT [list\|claim\|release\|hand\|merged] [AREA…]` | Works with the project's [claims table](03-modules.md#claimed-areas) (`[claims] file` in its `moonglow.toml`). `list` shows every area of the table and the module, and whose each is (`--json` too). `claim` and `release` mark the named areas as claimed or released by your builder code, as Claim This Area and Release Claim do. `hand` hands them to another builder (`hand --to CODE`), as the Claims Table's Hand To… does. `--force` acts on another builder's claim. `merged` marks the areas as merged, with their Tags as the module has them. The table is a file of the checkout, so commit it. |
| `mg used MODULE [--add NAME] [--remove NAME] [--kind KIND]` | Works with what Unused counts as used although nothing in the module names it: the `[used]` table of the project file (beside a `.mod`, `NAME.moonglow.toml`, made if there is none). The command lists the names. `--add` and `--remove` add or remove names or globs (repeatable). `--kind` is `scripts` (the default), `conversations`, or `blueprints`. An example is a script that `ExecuteScript` runs by a name made as the script runs ([What counts as used](09-build-and-test.md#what-counts-as-used)). |
| `mg builder-code PROJECT [CODE]` | Shows, sets, or (with `--clear`) removes your builder code in a module folder or nasher project. The code is kept in the project's `.moonglow/user.toml`, which version control leaves out. The ResRefs that the window proposes begin with your code. The command also shows what the team's `[resrefs] pattern` makes of a name. A pattern without `{code}` is its own prefix. Setting a code that holds claims in the project's claims table is reported ([Modules](03-modules.md#your-builder-code)). |
| `mg checks` | Lists the custom content checks that `mg verify` makes, with each one's id (a finding's `check` in the JSON), group, and what it holds to be true. |
| `mg verify MODULE --skip WHAT` | Leaves something out of the check (repeatable, or comma-separated: `--skip tilesets,models,2das`). You can leave out: a group (`references`, which is missing resources, or `tilesets`, `models`, `2das`, `objects`, `module`, or `plugins`). One check by id (`set-hole`, as `mg checks` lists them, or a plugin's check as its findings name it). A category of missing references (`references:creatures`, the categories of Build Module's Missing Resources). References that only the player's own content has (`references:override`, `references:userpatch`, `references:workshop`, or all three with `references:local`). A hak (`hak:NAME` or `NAME.hak`), or the haks that a glob matches by name (`hak:cep2*`, `hak:cep2_{core,tex}`, `cep2*.hak`). `override`. `development`. One resource (`ttr01.set`, a tileset with its tiles' models, `appearance.2da`, or a model). Resources that a glob matches on their whole name, ignoring case (`ashto_*.mdl`, `[tz]cn01.set`, `c_horse_pack?.mdl`, `{helm,ashto}_*.mdl`, by [the rule](09-build-and-test.md#verify-module) of `[used]`). A comma inside `{a,b}` does not separate words. A glob in a group, check, or category, and an unreadable glob, are refused. The project file's `[verify] skip` list applies too. Skipped items are not checked, and the tilesets and models of a hundred haks take most of a Verify's time. The JSON's `skipped` has an object for each word, with `from` (`project`, `--skip`, or both) and, for a resource or glob, `matched` (the resources left out, or the haks that a hak glob left out, as `hak:NAME`). The text output gives the same as `left out` lines. A word that leaves nothing out, or a project file word that Verify cannot read, gives a warning (on stderr, or in the JSON's `notes`). Only the rest count toward a failure. |
| `mg verify MODULE --timings` | Also prints the time of each part of the check to stderr, without changing the report. The parts are opening the module, the haks, each group's checks, the total and longest time of tilesets, 2DAs, materials, and models, and each check of the module's areas, objects, and blueprints (added up). Each of those files is read once, on every core, for all these checks. |
| `mg verify MODULE --plugins DIR` | Also runs the checks of the plugins in `DIR` (a plugin's folder, or a folder of plugins), and their problems count with the others. A project's own plugins (its `plugins/`) run as you allowed them in Moonglow. A note says which plugins did not run. |
| `mg verify MODULE --allow-project-plugins` | Runs all the project's script checks, even those you have not allowed. Each external program still needs its own permission. This is for a build pipeline, where nobody is asked ([A project's own plugins](15-plugins.md#a-projects-own-plugins)). |
| `mg verify MODULE --fix CHECK` | Makes the fixes that a check's findings offer, and saves (repeatable). Give a check's id, as a finding's `check` says it: `tag-unique`, `area-variables`, `var-runtime`, `static-transform`, `example.tag-conventions/tag-case`. Each fix is made as Verify Module's button makes it. If an earlier fix changed what a fix would change, that fix is refused and named. An earlier fix that removes items is followed, so two variables of one object both go. The report is of the module as the command found it, with a `fixed` line for each fix. Only unfixed errors make the command fail. `--dry-run` says which fixes it would make and changes nothing. Without `--fix`, nothing is changed. A check that does not exist (mistyped, or a plugin check that `--plugins` does not name) is an error, not "nothing to fix". A plugin fix that asks something (it runs a command) is not made, and the command says so. |
| `mg plugin list DIR…` | Lists the folders' plugins with their commands, checks, events, exporters, importers, wizards, panels, [material previews](17-plugin-api.md#material-previews), and settings. For a plugin with a preview, the JSON `preview` object gives its `id` and object `kinds`. Each command includes its submenus, as in `Make › Crafting › Workbench`. Each setting has a kind, scope, and value. `--project PROJECT` adds the project's own plugins, each with your answer (`allowed`, `not asked`, `changed since allowed`, `denied`), digest, and settings values in the project. An external program's entry has its interpreter and file digest. The JSON `program` object gives `file`, `interpreter`, `description`, `digest`, and, for a folder you named, `allow_with`. |
| `mg plugin allow PROJECT [ID…]` | Allows the project's script plugins as they are now (all of them without ids). External programs need a separate answer. Moonglow asks the same question when the project is opened. `--deny` keeps the plugins off. The answer is kept in Moonglow's own folder (`project-plugins.toml`), never in the project, by the project's place on disk, the plugin, and a digest of the plugin's files. A changed plugin is asked about again. A yes holds for the same files wherever the project is (moved or copied). |
| `mg plugin allow PROJECT ID --external` | Allows one [external program](15-plugins.md#external-programs) with your own rights. `--deny` withdraws permission. The answer in `external-programs.toml` is for this project, id, set of files, and interpreter. |
| `--allow-external ID=sha256:DIGEST` | Allows one program from a folder you named for this run of `mg plugin run`, `mg plugin test`, `mg verify`, `mg set`, `mg apply`, or `mg bake-walkmesh`. Repeat for more programs. Check the files first. Copy the option from `mg plugin list DIR`. The digest covers the files, excluding the interpreter found on your PATH. The program runs with your rights. Neither `--yes` nor `--allow-project-plugins` gives that permission. |
| `mg plugin allow --prune` | Removes script and external program answers kept for projects that are no longer on disk, such as a removed checkout or worktree, and lists each one. It does this only when you ask, never on its own. A project on an unmounted drive is not on disk either, so mount the drive first. A script can lose approval in another project that uses the same files. Each program has its own answer per project. Installed programs keep their answers. Moonglow asks again about a project that ran on it. |
| `mg plugin check DIR…` | Reads each manifest. For a script, it checks that the code loads within 5 seconds and registers what the manifest declares. A file can be an archive of one or more plugins, checked as the installer does, along with each plugin inside it. It also reads a folder's test files (`tests/*.toml`) without running them, and finds an unreadable test file, a test of something that the manifest lacks, and a missing fixture. For a program, it reads the files without starting it. |
| `mg plugin test PLUGIN` | Runs a plugin's own tests. PLUGIN is a plugin's folder, or a folder of plugins, in which case each plugin with tests is run, with its lines under its id. The tests are `tests/*.toml` in the plugin's folder: each with a fixture module and what the plugin's checks, commands, and events must make of it ([Writing plugins](16-writing-plugins.md#a-plugins-own-tests)). The command prints one line per test, `ok` or `FAIL` with what was wrong, a `note` under a passed test that lacked a game resource it read, and a summary. It fails if a test fails or there are none. `--module FIXTURE` runs every test on another module. The fixture is never written. A test reads game data from the game that `mg` finds (`--root`), or from the test's own `root`. With `root = false`, it reads no game. Over either, it reads its own game resources folder (`game/` beside the test file), which is all that it reads without a game. A test can run one of Moonglow's own checks on its fixture (`builtin = "tag-unique"`), by the fixture's project file. |
| `mg plugin run MODULE PLUGIN COMMAND` | Runs a plugin's command on a module and saves, applying its edits as one command, all or none. `--answer ID=VALUE` fills a form field, and the other fields take their defaults. `--file PATH` is the file or folder that the plugin gets where it asks, in the order asked. `--yes` agrees where the plugin asks, including to the haks that it writes. Haks go into `--hak-dir DIR`, or else the user folder's `hak`. `--dry-run` prints the edits (a file that `mg apply` reads) and changes nothing. With `--event`, COMMAND is the id of something that the plugin does by itself, run as the window would run it then ([its events](17-plugin-api.md#ctxevent)). `--changed NAME` names a resource that the save changed or writes, or that was made (repeatable). With none, all the module's resources are named. `--was MODULE` is the module as before a save. Its resources are the old ones, and the different resources are what the save writes. `--select` names the objects placed or pasted, and `--by` names what made them. What a `resource-saving` handler says goes in the notes (and the JSON's `said`), and a refusal fails the run. Settings come from the module's project files, or else the defaults. `--setting ID=VALUE` gives one setting for the run. What the plugin sets (`ctx.settings:set`) is kept in the project's files. A `user` scope setting is kept where Moonglow keeps those: its own folder's `plugin-settings.json`, which it shares with the window and which a run also reads. With `--dry-run`, the command says what the plugin sets and does not keep it. |
| `mg plugin export MODULE PLUGIN ID OUT` | Runs a plugin's exporter (plugin API 0.6), as File › Export does, writing the file OUT, or into the folder OUT for a folder exporter (made if missing). The module does not change. `--select` names what to export. An exporter for the selection warns without it. `--answer`, `--answers`, `--setting`, and `--file` work as for `mg plugin run`. `--dry-run` writes nothing. The JSON's `files` are the files written. |
| `mg plugin import MODULE PLUGIN ID SOURCE` | Runs a plugin's importer (plugin API 0.6), as File › Import does. It reads SOURCE, a folder or a file of the kinds that its manifest names (other kinds are refused), and saves the edits as one command, all or none. The options of `mg plugin run` apply: `--yes` and `--hak-dir` for a hak that the importer writes, and `--dry-run`. |
| `mg plugin wizard MODULE PLUGIN ID` | Runs a plugin's wizard (plugin API 0.6). Each page is answered from `--answers FILE` and `--answer ID=VALUE` over it. `--answers FILE` is a JSON object of field values by id (`{ "name": "Smithy" }`). The other fields take their defaults. The command goes from page to page and saves the edits of the wizard's Finish as one command. A page check that objects is an error. The command reports it and saves nothing. `mg plugin run` takes `--answers` too. |
| `mg plugin tidy PROJECT [PLUGIN…]` | Tidies the kept plugin settings, as Tidy Up on the settings' form does, for the project's own plugins and those you name. It removes a value that is not of its setting's kind or has no setting (the default is then used, as before). It moves a value in the wrong scope's file to the right one. It works in the project's files and in Moonglow's own file (scope `user`). It leaves another plugin's table alone and says so. `--dry-run` says what it would do. |
| `mg plugin pack PLUGIN` | Packs a plugin's folder into an archive to share (`ID-VERSION.zip`, or `-o FILE`). It checks the plugin first and leaves out hidden files and the `tests` folder. |
| `mg plugin install FILE FOLDER` | Installs a plugin from its archive into a plugins folder, as Plugins › Install Plugin from File does. The archive is checked, and no part of it runs. `--replace` installs over the same plugin from an earlier archive install. An archive of several plugins installs each into its own folder, all or none. If one is installed already and you do not give `--replace`, none are installed. Its JSON is `{ "plugins": [...] }`. |
| `mg plugin remove ID FOLDER` | Removes by id a plugin that was installed from an archive into a plugins folder. A plugin put there by hand is left alone. |
| `mg nui new MODULE NAME` | Adds a NUI window to the module and saves: its layout (`NAME.jui`, a window with a Close button) and what the [NUI Creator](18-nui-creator.md) keeps about it (`NAME.txt`). NAME is 1 to 14 lower-case letters, digits, or underscores, because the scripts add `_o` and `_e`. A name whose resources the module has is refused. `--dry-run` lists the resources and adds none. If a nasher project's sources leave out `.jui` and `.txt` files (`src/**/*.{nss,json}`), the command says so and gives the `include` line to add (with `--json`, `left_out` and `include`). `validate` and `generate` say it too. If one `include` line would take in another target's files, `include` has several lines with a comma between them. For a window that only another target (such as a hak) packs, `validate` names that target. `left_out` can list such files, and `include` is absent if there is no line to add. |
| `mg nui validate MODULE NAME` | Checks a NUI window as the NUI Creator does: the game's NUI functions take the layout, and every bind has a value. It prints each problem, fails on errors, and changes nothing. With `--json`, the result has `errors`, `warnings`, and `findings` (each with `severity`, `path`, and `message`). |
| `mg nui generate MODULE NAME` | Writes the window's scripts and saves, as **Build & Compile** does in the NUI Creator: the include that opens the window (`NAME_o.nss`) and the window's event script (`NAME_e.nss`, compiled), which keeps your code. It also compiles again the scripts that include the opener, as `mg compile` does, and remembers them in the same place. The window's scripts are all or none. A window with errors, an opener or event script edited by hand, or one that does not compile, changes nothing. If a script of yours includes the opener and does not compile, the command prints it, and it keeps its old compiled script. The window is still built and saved, and the command fails, as `mg compile` does, so that a pipeline stops there. With `--json`, the result has `failed` and `errors`, as `mg compile` gives them. `--dry-run` checks and compiles, lists the resources, and writes none. `--ndb` also makes each compiled script's debug file, as `mg compile --ndb` does. To see the window in the game, use Build › Test Module. A window can send its events to the module's own event script (`event_function` in its settings). `NAME_e.nss` is then an include, compiled through a caller with the scripts that include it. A bare `return;` in a handler's section becomes `return TRUE;` there. In a script of its own, `return TRUE;` or `return FALSE;` becomes `return;`. Each change is printed with its section and line. With `--json`, the result has `returns`, each with `section`, `line`, `was`, and `now`. |
| `mg nui render MODULE NAME` | Draws a NUI window into a PNG, as the NUI Creator's preview does, with the game's skin, pictures, and fonts from the installation and the module's haks. Nothing is selected. `-o FILE` sets the file (default `NAME.png`). `--scale S` is the UI scale from 0.25 to 4 (1 is 100%). The picture has S pixels per point. `--size WxH` sets the window's size in points instead of its geometry's. `--state STATE[:ID[@ROW]]` draws a control in a state. With an ID, it draws that control (in a list, in every row, or with `@ROW`, only that row, counted from 0). Without an ID, it draws every control in that state. The states are `normal`, `hover`, `pressed`, and `disabled`, as the State list of the Creator's View popover shows them. Repeat for more (`--state hover:send --state disabled:cancel --state pressed:read@2`). A row's state wins over its ID's state, which wins over every control's state. A control disabled by its ID disables what is in it. A control that its binds disable stays disabled. `--binds FILE.json` sets binds as a script would with `NuiSetBind`, in place of their first values. The file is one JSON object of names and values. A value is a string, a number, a boolean, an array for a list's rows, `{"r","g","b","a"}` for a color, or `{"x","y","w","h"}` for a rectangle. A list is then drawn with the rows that a character would see. The command reports a bind that no property reads, and a value that the properties reading the bind do not take, as the checks do for first values (a color without its `a`, or text for a list's row count). A number where text is bound is drawn as text without a message. `--variant NAME` shows a swap layout variant (a key of the settings' `views`) in its group, or as the whole window, in place of what the group holds at first, as `NuiSetGroupLayout` would. Repeat for other groups' variants (`--variant details --variant notes`). The whole window's variant comes first, then the others in the order given, so a group that a variant holds can show another variant. The command refuses an unknown ID, a row that its list does not have (or `@ROW` for a control in no list), an unknown variant, two variants for one group, and a repeated state. MODULE can instead be a window's `NAME.jui` file alone, with its `NAME.txt` and the pictures that it names beside it. It needs a GPU and chooses the graphics backend automatically. `--backend vulkan`, `--backend dx12` (Direct3D 12), or `--backend metal` requires one, and if it is unavailable, the command fails without writing the PNG. A recognized `WGPU_BACKEND` environment setting overrides the option, and the command says when this happens. The JSON report gives the backend in `backend`. Without the game, it draws without the skin and says so. It is the preview, not the game, so check spacing and events in Test Module. The command changes nothing. |
| `mg nui layout MODULE NAME` | Shows where the preview puts each control, using the same layout as `render`. For each element, it gives its JSON pointer, `kind`, `id`, the binds that it reads, the text that it shows (a text field's value, or its placeholder while empty), and `x`, `y`, `w`, `h` in window points, with the window's top left corner (title bar included) at 0, 0. It also says whether the element is `hidden`, `zero_sized`, `clipped`, `out_of_view`, `overlaps` a neighbor, or cuts its text (`cut_text`). The canvas lays neighbors out apart, so `overlaps` finds only what the element's own layout puts over another element, not where the game would lay the window out differently. For text past the bottom of a box that does not scroll, `needs_height` gives the height in points that shows all of it. A non-normal `state` is given (`hover`, `pressed`, `disabled`). Each list row has its own entries, including rows out of view (`out_of_view` where scrolling would bring them into view). The limits are the first 512 rows of a list and 4,096 rows of a window's lists together. A list inside another list's row has the rows that this row shows. A list with rows left out is named in `issues`. The command also gives the window's `width`, `height`, `body`, its `title`, and whether the title is cut because it is longer than its bar (`title_cut`). `issues` has the pictures and fonts not found, and what it says of your binds. `--scale`, `--size`, `--state`, `--binds`, `--variant`, and a `.jui` file work as for `render`, so the rectangles match the picture. With a variant, paths are of the window as shown. Without `--json`, it prints one line per control. It refuses a JUI that reads as JSON but is not an object (a list or number), as the editor and `render` do. It does not need a GPU. |
| `mg nui schema` | Prints the form of the settings file (`NAME.txt`, `moonglow.nui/1`) as a JSON Schema, with each key's type, default, and use, and the form of each handler. `--jui` prints the layout's form (`NAME.jui`) as a JSON Schema, made from the checks' own tables: the window's properties and each control's properties by `type`. Each property has its value kind, and whether a bind can give it or `nw_inc_nui` makes it static. For what the checks hold beyond that, see `validate`. `--layout` prints a new window's layout, and each control as the Creator adds it, without a width. Its description says what that makes of the controls. Most controls keep 150 points. Labels, lists, and layouts take their column's width. A column is as wide as its widest control, not the window. |
| `mg nui import MODULE SOURCE…` | Brings NUI windows into the module and saves: for each, the layout, the settings (when they are the Creator's), and the event script source (`NAME_e.nss`). The sources are `.jui` files (with what is beside them), folders, ERF archives (`.erf`, `.hak`, `.mod`), or zip files, as the NUI Creator's **Import…** brings them. It does not bring the opener or compiled scripts, which `generate` writes. A different window of the same name in the module is refused, unless you give `--replace`. `--dry-run` lists the resources. Each window is checked as `validate` checks it. |
| `mg haks MODULE` | Shows what the module's haks provide, where they conflict, and which game resources they override. |
| `mg haks MODULE --usage` | Shows which resources of each hak the module reaches and which nothing reaches. The module reaches the tilesets, tiles, edge tiles, and replacement textures of areas, the looks and sounds of objects and blueprints, scripts and what their strings name, the textures and materials of every model, and the icons and visuals of the feats, spells, skills, and classes of a used table. It prints one line per hak (used of all, bytes used of all, unused, shadowed, not judged). With `--json`, each used resource has what reached it first ([Modules](03-modules.md#what-the-module-uses-of-its-haks)). |
| `mg minimap MODULE AREA OUT.png [--size PX] [--map-notes]` | Makes an area's minimap as a PNG, laid out as the game's map draws it. `PX` is pixels per tile, from 1 to 1024. The picture is at most 256 MiB, 8192 by 8192 pixels, which the largest area (32 by 32 tiles) reaches at 256. `--map-notes` marks the enabled map notes as the game's map does. With `--json`, `map_notes` lists each note's tag, text, and place in the picture. |
| `mg minimap MODULE AREA… --to FOLDER [--all] [--force]` | Makes the minimaps of several areas (`--all`: every area), each as `AREA.png` in `FOLDER`. Existing files are written over only with `--force`. |
| `mg nwsync MODULE REPOSITORY` | Publishes the module's haks and talk table for NWSync into a repository folder, as `nwn_nwsync_write` does. The options are `--with-module` (with `--name`, `--description`, `--uuid`), `--group-id`, `--no-latest`, `--limit-file-size MB`, `--force`, `--dry-run`, `--level N`, and `--write-origins`. `--level N` is the data files' zstd level, 1 to 22 (default 3, as `nwn_nwsync_write`). `--write-origins` also writes the manifest's origins file (`manifests/HASH.origin`), as `nwn_nwsync_write --write-origins` does. It gives each hak and file by file name with its resources, and tells Moonglow's reader which of the module's haks the manifest holds (`origins` and `origin_containers` in the JSON). The command prints the manifest's hash. `--upload` then sends the folder to the web server by the project's `[nwsync] upload`, and `--upload "COMMAND"` by that command. The upload command runs in the folder once per part (the data, then the manifests, then `latest`, left out with `--no-latest`), each after the last succeeds, with output to standard error. Give `--upload` after the folder, or as `--upload=COMMAND`, because a word after `--upload` is taken as its command ([Uploading to the web server](09-build-and-test.md#uploading-to-the-web-server)). |
| `mg nwsync-prune REPOSITORY` | Tidies an NWSync repository, as `nwn_nwsync_prune` does. It removes data files that no manifest names and that were written more than `--min-age` seconds ago (two weeks by default), the folders that they leave, and the `.json` of removed manifests. It reports what it cannot repair: `latest` naming no manifest, a manifest without its `.json`, or a needed data file that is missing. `--dry-run` says what would go. First delete the manifests that no server names any more ([Publish to NWSync](09-build-and-test.md#publish-to-nwsync)). `--upload "COMMAND"` then sends the folder as `mg nwsync --upload` does, but manifests before data. `rsync -a --delete {part} …` removes on the server what the prune removed, a manifest before its data. |
| `mg nwsync-status [MODULE]` | Shows how much of a module's [NWSync content](09-build-and-test.md#nwsync-content-instead-of-haks) is here, for the manifest of the server that the project names (`[nwsync] source`). `--source URL` gives another server or a repository folder (a path from where `mg` runs, or `file://…`). It then ignores the project's pinned manifest, which belongs to the project's own server, and says so. `--manifest latest\|SHA1` chooses the manifest. It shows where it found the manifest, its resources and data files, and how many of those the game's NWSync storage (only read) and Moonglow's cache (`--cache DIR`) have, how many neither has, and whether the server publishes its origins file. `--user-dir` and `--no-user-dir` work as for other commands. It asks no server without `--online`, which first asks for the latest manifest and downloads only that. It signs in where `.moonglow/user.toml` has a [sign-in](09-build-and-test.md#a-private-server) for the server, says so, and never shows the sign-in (JSON `signed_in`). |
| `mg nwsync-pull [MODULE]` | Downloads a module's NWSync content: the server's latest (or pinned) manifest, and the data files that neither the game's NWSync storage nor the cache has. They go into the cache, never the game's storage. `--jobs N` sets the files downloaded at once (8). Each file is checked against its SHA-1. `--sample N` downloads only N files. Downloads stay, so run it again to continue. If the server is out of reach, it uses the newest manifest here, with a warning. It signs in as `nwsync-status --online` does. It fails after naming any data file that could not be downloaded. |
| `mg nwsync-haks [MODULE]` | Writes a module's haks and talk table from its [NWSync content](09-build-and-test.md#testing-with-nwsync-content), as `mg serve` does for its server. With an origins file from the server, it writes each hak that the file names, with what it lists. Without one, it spreads the manifest's resources over the module's haks that are not on disk, each under 2 GiB. A hak or talk table on disk that is newer than the manifest is not written, and the command says it used the disk file over the manifest. The feminine talk table comes with the table. It reads from the game's NWSync storage and the cache, so run `mg nwsync-pull` first for what neither has. It writes into the cache and does not rewrite a hak that it wrote before, for any manifest. It shows each hak, whether it was written now, and how long it took. `--out DIR` puts them in `DIR/hak` and `DIR/tlk`, as hard links or else copies. `--copy` makes copies. Each file is made beside the one that it replaces and moved into place. `--out` refuses your own NWN folder, whether the game is installed or not. `--all` writes every hak that the origins file names. `--jobs N` sets how many at once (4). `--source`, `--manifest`, and `--cache` work as for `nwsync-status`. With `--source` and an origins file but no module, it writes every hak that the file names. |
| `mg nwsync-cache-prune [MODULE]` | Removes from Moonglow's NWSync cache what no kept manifest needs: data files, written haks and talk tables, and manifests and their files ([Cleaning up the cache](09-build-and-test.md#cleaning-up-the-cache)). It keeps the module's manifest and its pinned one, the newest that each server named, and the last `--keep N` used (`N` is the project's `[nwsync] keep`, or else 3). Changes within `--min-age HOURS` (1) stay. `--dry-run` says what would go. `--cache DIR` sets the cache. A server's latest or recently used manifest that cannot be read here is passed over and reported (`passed_over` in the JSON). It never touches the game's NWSync storage. It is not `mg nwsync-prune`, which tidies a server's repository. |
| `mg attach MODULE FILE…` | Copies haks and a talk table into the user folder's `hak` and `tlk`, from anywhere or from a `.zip`, `.7z`, or `.rar` archive. It lists the haks at the top of the module's hak list in the order given, names the talk table, and saves. `--replace` replaces different files of the same names there. |
| `mg serve MODULE` | Runs the module in the game's dedicated server and prints its logs. `--no-nwsync` takes the haks and talk table from disk, not from the project's NWSync server. See [Running a module in the server](#running-a-module-in-the-server). |
| `mg test MODULE [--filter TEXT]` | Runs the module's `test_*` scripts in the server and reports what they assert. `--no-nwsync` works as for `mg serve`. See [Testing scripts in the server](#testing-scripts-in-the-server). |
| `mg watch PROJECT --dev-dir FOLDER` | Follows a module kept as files while you edit it, putting changed scripts (compiled) and blueprints into a development folder. `--no-nwsync` with `--serve` or `--test` works as for `mg serve`. See [Following a project as you edit](#following-a-project-as-you-edit). |
| `mg compile MODULE [--uncompiled] [--all] [--ndb]` | Compiles the module's scripts and saves the module. It compiles scripts changed since `mg compile` or Compile All Scripts in the window last compiled them. Both remember this in Moonglow's data folder, not the module. `--all` compiles every script. `--uncompiled` compiles only scripts without a compiled version, and remembers them as compiled too. `--ndb` also makes each script's debug file (`.ndb`), and compiles again a script that has none. A script that does not compile is printed, what compiled is saved, and the command fails, also with `--json` (`failed` and `errors` say which script), so a pipeline stops there. |
| `mg export MODULE NAME.EXT… -o OUT.erf` | Exports resources with what they use (`--keep-factions`, `--comment`). The archive's description records the git commit, Moonglow's version, and the module. |
| `mg export MODULE NAME.EXT… --files -o FOLDER` | Writes the named resources as loose files in FOLDER. A script comes with its compiled `.ncs` and `.ndb`, and an area with its `.git` and `.gic`. This is for the game's `development` or `override`, or a server's. |
| `mg import MODULE PATH… [--overwrite] [--dry-run]` | Imports an archive, or loose files and folders, into the module and saves it. For an `.erf` alone, it says what a Moonglow export was made from, and warns if the module's git checkout is now at another commit. Each loose file is a resource by its name (`guard.utc`). A folder gives its files and those of its subfolders, as `mg export --files` writes them. Without `--overwrite`, the module's existing resources are kept and named. It refuses, with the reason, what is not a module resource: no ResRef, no type, a GFF that does not read as its type, a resource given twice, `module.ifo`, or an archive among files. File › Import Files refuses the same. A script without its compiled script is compiled, with the scripts that include it. A script that does not compile is named. `--dry-run` says what would happen and saves nothing. The JSON has `added`, `replaced`, `skipped`, `new_areas`, `refused` (`file`, `why`), `compiled`, `not_compiled`, and `warnings`. |
| `mg refs MODULE NAME.EXT` | Shows where a resource is used, and the script strings that spell it. `--tag` does this for a tag. For a script, it also shows the cells of the game's 2DAs, as the module sees them, that run it (`run by the game\tspells.2da row 12, ImpactScript`, if the game is found), and the project file's `[used]` glob that counts it as used. A script string's line is shown in the codepage that the game reads scripts in, as `mg lsp` reads them: your user folder's `settings.tml` (Windows-1250 for a Polish game), or the module's own `encoding.2da` table. The scripts' bytes are unchanged. |
| `mg rename MODULE NAME.EXT NEW` | Renames a script, area, conversation, or blueprint everywhere, and saves. `--strings` changes script strings too. A script's name in the module's own 2DAs follows (`in_tables` in `--json`). The command warns of hak table cells that still name it (`hak_cells`). `NEW` is letters, digits, and `_`, made lower case, as Aurora writes ResRefs. Other characters are refused. A NUI window (`NAME.jui`) goes with its settings and two scripts, the scripts that open it follow, and it is built again under its new name, as `mg nui generate` builds it (with `--json`, `built`, and `compiled` with what did not compile). A script of yours that opens the window and does not compile under the new name is printed and left without a compiled script, because the old one was of its text before the rename. The command still renames, builds, and saves the window, and fails, as `mg nui generate` does, so that a pipeline stops there. It also fails, with the rename saved, if it cannot build the window at all. The warning says why. Then run `mg nui generate`. |
| `mg update-instances MODULE [NAME.EXT…]` | Makes placed objects again from their blueprints, and saves. With no blueprints named, it does all of the module's blueprints, as **Edit › Update All Instances** does. `--area AREA` does one area. |
| `mg bake-walkmesh MODULE --area AREA --object N…` | [Bakes](04-areas.md#selecting-and-arranging-objects) the walkmeshes of placed placeables to their visual transforms, as **Position › Bake Walkmesh to Transform** does, by the project's `[bake]`. For each placeable, it makes a copy of its model in the project's hak and a row in the rows file, sets the placeable's Appearance to that row, and saves. `N` is the placeable's number in the area's list, from 0 (`mg find MODULE --type utp --area AREA` gives it). Placeables with the same transform share one bake. `--unbake` sets each back to the row that it copies. `--dry-run` says what it would make, and writes nothing. |
| `mg dialog-export MODULE NAME.dlg OUT [--language CODE]…` | Writes a conversation as plain text, CSV, Twine, or Ink, by the extension of `OUT` (`.txt`, `.csv`, `.twee`, `.ink`). A CSV has a column for each language that its lines have text in (`text_fr`, `text_de_f`…). `--language fr` adds a column to translate into. `mg dialog-import` reads these files back. |
| `mg dialog-export MODULE NAME.dlg… --to FOLDER --format FORMAT` | Writes several conversations into a folder, made if missing, one file each named after the conversation: `NAME.ink`, `.twee`, `.txt`, or `.csv` for `--format ink`, `twine`, `text`, or `csv`. The module tree's [Export as Ink… and the rest](02-main-window.md#the-module-tree) write them the same way. `--all` writes every conversation. Existing files are written over only with `--force`. Without it, nothing is written and the files are named. A missing conversation name is reported, the others are written, and the command fails. With `--json`, the result has `written` (each with `conversation` and `file`) and `failed` (each with `conversation` and `error`). |
| `mg dialog-import MODULE FILE [--name NAME] [--force]` | Reads a Twine or Ink story into the module as a conversation named after the file (or `--name`), or reads a CSV export's text back into its conversation, and saves. A story replaces a same-named conversation only with `--force`. Without it, the command fails and writes nothing. Where the story says none, that conversation's end scripts and other [settings of its own](06-conversations.md) stay. |
| `mg replace MODULE FIND WITH` | Replaces text in the module's names, descriptions, conversations, and journal, and saves. The options are `--match-case`, `--whole-word`, `--only names,journal,…`, and `--dry-run`, which only lists the strings. `--only` also takes `tags`, `resrefs`, `variables` (names and string values), `fields` (the other text fields), and `all`. `resrefs` does not include a resource's own name, which `mg rename` renames. `--regex` makes FIND a regular expression, and WITH can name its groups (`--regex '^wp_(.*)_1$' 'WP_${1}_EXIT'`). The command warns if it makes a tag that another object has, as `mg set` does. |
| `mg set MODULE NAME.EXT FIELD=VALUE…` | Sets fields of a resource and saves. A field is a path from the resource's root (`Tag`, `/ClassList[0]/ClassLevel`), and it keeps its type. `--remove FIELD` removes a field. `--dry-run` prints the change and makes none. `--plugins DIR` (repeatable) and the project's own allowed plugins look at what is saved, as before a save in the window. A refusal is an error, and nothing is written. A warning is a note ([what plugins do by themselves](15-plugins.md#what-plugins-do-by-themselves)). |
| `mg apply MODULE EDITS.json` | Applies a file of edits (below) and saves, all of them or none if one does not apply. `-` reads standard input. `--dry-run` only checks. `--plugins DIR` works as for `mg set`. Both commands warn of a tag that they put on more than one object, as the window's [Duplicate Tags](04-areas.md#duplicate-tags) says it. With `--strict` (also on `mg set`), a plugin's save warning stops it too, as a refusal does. |
| `mg areas MODULE [AREA…]` | Lists the module's areas. These options narrow the list: `--match TEXT` (every word of it in the name, tag, or ResRef), `--tileset`, `--interior` or `--exterior`, `--underground` or `--above-ground`, and `--natural` or `--artificial`. These narrow it by what areas hold: `--where FIELD=VALUE` (a field of the area or of its sounds and music, with `*` as in tags, and a row by label or name too), `--where-var NAME=VALUE` (a variable, with its value if given), and `--music ROW` (by day, night, or in battle). These change each of the areas and save: `--set FIELD=VALUE`, `--var NAME=VALUE`, `--remove-var NAME`, `--static-placeables` or `--dynamic-placeables`, `--grass MATERIAL:TEXTURE:DENSITY:HEIGHT[:R,G,B[:R,G,B]]`, `--remove-grass MATERIAL`, `--tileset-grass yes\|no`, `--lighting-scheme SCHEME` or `--lighting NAME`. `--dry-run` only lists the changes. `--all` changes every area. A field that holds a row also takes the row's label or name (`--set MusicDay=mus_cave`, `LoadScreenID=...`). `--names` shows the changed rows by name, `57 (Cave)` (`from_name` and `to_name` in the JSON). |

A module is a `.mod` archive, a module folder, or a nasher project.
`mg compile` and `mg import` write it in place. For an archive, the
previous version is kept beside it (`mymodule.mod.bak`). A `.mod` is read
and written as the `.mod`, as the game's server reads it, even if a folder
of its name (in any case) is beside it. (The window asks about such a
folder.) A note (in the JSON's `notes` too) says so and that the folder is
left as it is. To work on the folder, name the folder. A command that
saves a module folder leaves what another program changed there
meanwhile, as the window does.

A command that changes blueprints keeps the module's custom palettes, as a
save in the window does ([the custom palettes](05-blueprints.md)).
`mg set`, `mg apply`, `mg import`, `mg replace`, `mg rename`, and
`mg plugin run` update the palette entries of the blueprints that they
changed (name, category, and a creature's challenge rating and faction)
and say how many palettes changed. The names are read from the game. A
module without custom palettes does not get them. Without a game
installation, the palettes wait for the next save in the window or a
Build, with a warning.

For example, this command finds every placed creature in the area `keep`
whose tag starts with `GUARD` and that has no OnSpawn script set:

```text
mg find mymodule.mod --type utc --placed --area keep --tag 'GUARD*' --where ScriptSpawn=
```

These commands find every item (in a blueprint, placed, or carried) with a
variable whose name has `sDeidad` in it, then every item that gives a
bonus to Hide:

```text
mg search mymodule.mod --var '*sDeidad*' --type uti
mg search mymodule.mod --property 'skill bonus' --subtype hide
```

These commands find fighters without Alertness (`--not` goes before the
condition that it leaves out), then creatures that are fighters or have
the feat:

```text
mg search mymodule.mod --class fighter --not --feat alertness
mg search mymodule.mod --any --class fighter --feat alertness
mg search mymodule.mod --spell heal --spell-class cleric --haks-and-game
```

## Setting fields, and edit files

`mg set` changes fields of one resource and nothing else in it:

```text
mg set mymodule.mod guard.utc Tag=GATE_GUARD '/ClassList[0]/ClassLevel=5'
```

- You name a field by its path from the resource's root: its label, or a
  path through lists, as `/List[item]/Label`. Items count from 0. In a
  shell, quote the brackets.
- A field keeps its type. A field that the resource does not have takes
  the type that the game's files give it, or the type that you give:
  `MyFlag:byte=1` (`byte`, `char`, `word`, `short`, `dword`, `int`,
  `dword64`, `int64`, `float`, `double`, `cexostring`, `resref`,
  `cexolocstring`).
- Text set on a name or description becomes its English text. Its
  talk-table reference and other languages stay.
- `--remove FIELD` removes a field.
- You can set the faction of a creature, placeable, door, or encounter to
  0, or remove it, which the game reads as 0. The command sets it and
  warns of it, because the PC faction is the players' alone. Verify warns
  of it after that (`pc-faction`). Verify does not warn of a trigger's
  faction.
- `--dry-run` prints each field as it was and would be. With `--json`, the
  change under `"command"` is an edit file.

`mg apply` reads an **edit file**. Every change that the editors make is one
of these six edits, so a script can write any change as data, and Moonglow
applies it as the editors would.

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
  `mg apply` keeps the matching rows in the area's existing `.gic` file
  aligned. If the same command also edits a comment by index in that list,
  include the matching `.gic` list edits or use separate commands. See
  [editing lists in plugins](17-plugin-api.md#ctxedit).
- Values and list items are written as `mg gff` writes them (the JSON of
  neverwinter.nim and nasher).
- An edit can have a `"note"` for people about its purpose. For example,
  the conflict file of `mg merge-gff` says which conflict each edit is of.
  `mg apply` skips the note. It refuses any other unknown key, which is
  most likely a misspelling.
- `set_resource` takes `"text"`, `"base64"` (any bytes), or `"gff"` (a
  whole GFF as `mg gff` prints it).
- In a path, a label's `/`, `[`, `]`, and `~` are written `~1`, `~2`,
  `~3`, and `~0`. An empty label is written `~e`.
- Edits apply in order, each to the result of the one before. If one does
  not apply (no such resource, a path that leads nowhere, no such item),
  nothing changes, and the error says which edit.
- Edits are applied as you give them. Values that Moonglow's editors keep
  in step, such as an item's cost, are not recomputed.

## Several areas at once

`mg areas` does from the command line what **Edit › Edit Areas Together**
does in the Edit Areas Together tab (see [Areas](04-areas.md)). Without a
change, it lists your chosen areas: ResRef, name, tileset, and kind. It
lists every ARE that the module holds, and warns of an ARE that the area
list (`Mod_Area_list`) leaves out, because the game does not load that area
(`listed` in the JSON). Names are as the module tree shows them. That is the
talk table's string if an area has no name of its own, and the name in another
language if it has no English name.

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

- **`--lighting-scheme SCHEME`** applies a lighting scheme, as Area
  Properties' Lighting Scheme does. The scheme is an `environment.2da` row,
  by number, label (`InteriorDark`), or the list's name (`Interior Dark`).
  It sets the area's sun and moon colors, fog, shadows, day and night,
  weather, and each tile's lights, picked at random from the scheme's
  colors, as the toolsets pick them. It reads the game's `environment.2da`
  (with the module haks' table over it), so it needs the game installed
  (`--root`). It is applied before `--set`, which can change what it set.
  Each area is listed with its `LightingScheme` and how many tiles' lights
  changed. The command prints the number that it picks lights with, also
  for a `--dry-run` (`seed` in the JSON). **`--seed NUMBER`** picks them
  the same way again, so a dry run's lights are those of a run with its
  number, and you can repeat a run with the same result.

- **`--lighting NAME`** applies lighting kept in Moonglow (Area Properties
  › Visual › Saved Lighting, by name: `--lighting "Damp Crypt"`), or a
  lighting file (`dusk.lighting.json`, anywhere), as Saved Lighting does.
  It sets the Visual page's settings that the lighting keeps. Tiles'
  lights stay, unless you give **`--tile-lights`**, which picks each
  tile's lights at random from the colors kept with them (`--seed` picks
  them again). It is applied after `--lighting-scheme` and before `--set`.
  Kept lighting is in the `lighting` folder of Moonglow's data folder.
  `MOONGLOW_DATA_DIR` names another data folder.

- **`--grass MATERIAL:TEXTURE:DENSITY:HEIGHT[:R,G,B[:R,G,B]]`** gives each
  area its own grass on a surface material, in place of what grows there,
  as the game's `SetAreaGrassOverride` does. The material is a
  `surfacemat.2da` row, by number or label. The grass has a texture,
  density (tufts per square meter), height (meters), ambient color, and
  diffuse color (red, green, and blue, each 0 to 1). Without a diffuse
  color, it is the ambient color. Without both, both are the game's grass
  color, 0.5,0.6,0.3. Existing grass for the material is changed in place.
  **`--remove-grass MATERIAL`** removes it. **`--tileset-grass no`** turns
  the tileset's grass off, and `yes` turns it on. The grass is kept in the
  area's GIT, where the game reads it. See [Areas](04-areas.md#grass).

- **`--static-placeables`** sets Static on each area's placeables that lose
  nothing by it. It does not set Static on these: Useable placeables, those
  changed by a visual transform, those with a script, conversation, trap,
  inventory, or animation switched on, flickering lights that Custom Light
  made (where the game's data can be read), those with variables, those
  that the project file keeps dynamic, and those whose tags the module's
  scripts name as text. See
  [Areas](04-areas.md#static-placeables-many-at-once). Each placeable left
  dynamic is named with the reason (a note, and `left_dynamic` in the
  JSON). **`--dynamic-placeables`** clears Static on every placeable.

- **`--set FIELD=VALUE`** sets an `.are` field by its label
  (`SunAmbientColor`, `MoonFogAmount`, `ChanceRain`, `OnEnter`,
  `LoadScreenID`, `NoRest`…), an ambient sound or music field (`MusicDay`,
  `MusicNight`, `MusicBattle`, `MusicDelay` in milliseconds,
  `AmbientSndDay`, `AmbientSndNight`, `AmbientSndDayVol`,
  `AmbientSndNitVol`, `EnvAudio`), or a flag (`Interior`, `Underground`,
  `Natural`: `yes` or `no`). Other flags stay. A field keeps its type, and a
  value that does not fit it is refused. Numbers can be hexadecimal (colors
  are `0xBBGGRR`). Music and sounds are rows of ambientmusic.2da and
  ambientsound.2da.
- **`--var NAME=VALUE`** sets a scripting variable on each area, which keeps
  its others. The type is that of the area's variable, or else the type that
  the project's `variables.toml` describes, or else what the value reads as.
  `NAME:int=`, `NAME:float=`, or `NAME:string=` sets the type. The command
  says so if your type contradicts the description, or if the variable is
  described for objects other than areas. **`--remove-var NAME`** deletes a
  variable.
- All the changes are made, or none. If one cannot be made to one area,
  nothing is saved. The output lists each change (`area`, field,
  `from -> to`), and leaves out areas that already have the value.
- Names and comments, which are each area's own, are not set (`mg replace`
  changes text in names). List fields, such as a tile's own lights, are not
  set one by one. Variables are for `--var`. `--set Tag=…` sets the tag on
  each area, and the command warns of a tag now on more than one object, as
  `mg set` does.

## Running a module in the server

`mg serve MODULE` starts `nwserver` on a `.mod`, module folder, or nasher
project, on Linux and Windows (the game has no macOS server). A folder or
project is packed first, because the server loads only an archive. The
packed copy gets the scripts compiled that have no compiled script or
changed since `mg compile` or the window last compiled them, as `mg build`
would. The server runs only compiled scripts. The command says which script
does not compile. The sources stay unchanged. A project's own talk table
kept as JSON is made into the server's `tlk` folder, in place of the one in
your tlk folder. With several, the command uses the game's language.

- **Private unless asked.** The server is not listed unless you give
  `--public`. It gets random player, DM, and admin passwords, which the
  command prints. `--player-password`, `--dm-password`, and
  `--admin-password` set them. Listed or not, the server still looks up
  Beamdog's master server when it starts.
- **Its own user directory.** The server's vault, database, settings, and
  logs stay in `runs/serve` under your Moonglow data folder:
  `$XDG_DATA_HOME/moonglow` or `~/.local/share/moonglow` on Linux,
  `~/Library/Application Support/Moonglow` on macOS, and
  `%APPDATA%\Moonglow` on Windows. `MOONGLOW_DATA_DIR` sets another data
  folder. Each module reuses its folder, and concurrent runs get numbered
  folders (`-2`, `-3`, and so on). If the data folder cannot be found or a
  run folder cannot be locked, the command stops. Older runs in the
  system's temporary folder stay there.
  The command links the module's haks and talk table into it from your NWN
  folder, which it only reads. `--dir FOLDER` names another folder. Your own
  NWN folder is refused without `--real-user-dir`. With it, the server gets
  the module as `NAME.moonglow.mod` in your `modules` folder. Your own
  `NAME.mod` and `NAME.mod.bak` stay. Haks and talk tables put in your
  folder are symbolic links, or copies if links cannot be made. A later run
  can update a link. It leaves regular files, even copies from an earlier run.
  It uses a file with the same bytes and stops if it would have to
  replace one.
  The server's `development` folder is a link to yours (the user folder
  that `--user-dir` names, or the one that `mg` finds), as Test Module has
  it. Your work there is left alone. If the `development` folder of a
  `--dir` has files of its own, it is kept, and the run says so. An empty
  one, as the server makes when it starts without the link, gives way.
  `--no-development` gives the server no `development` folder and removes
  an earlier run's link. `--no-user-dir` does the same, for a script that
  runs `mg serve` without naming a user folder, where the folder found is
  your own.
- **A module whose project names an NWSync server** (`[nwsync] source`,
  [NWSync content instead of haks](09-build-and-test.md#nwsync-content-instead-of-haks)):
  the command writes the haks that the server's manifest hands out into
  Moonglow's cache and hard links them into the server's `hak` folder, over
  any same-named hak on disk. If the manifest has them, it also puts the
  server's talk table (and feminine table) into `tlk`. If manifest data is
  not downloaded yet, the run stops before the server starts: "the module's
  NWSync content (URL): N data files … are not downloaded yet: … run mg
  nwsync-pull". A hak or talk table on disk that is **newer than the
  manifest** is used instead, and the command says so ("hak x on disk is
  newer than the NWSync manifest: used over it"). An older one stays under
  the manifest, as in the game. Without the server's origins file, a hak on
  disk is never replaced with a slice of the manifest, which is spread over
  the other haks. `--no-nwsync` takes everything from disk for this run, as
  without a server. `mg test` and `mg watch` take it too. `source = ""` in
  your own `.moonglow/user.toml` does this always.
- **What it prints.** The port, folders, and log paths, then script messages
  from `WriteTimestampedLogEntry` and the engine's errors and warnings.
  `--marker TEXT` marks log lines that contain that text.
- **On Linux**, `mg serve` also prints the server's console, which reports
  when the module has loaded. Type server commands such as `status`, `say`,
  and `exit` here, or commands from NWNX.
- **On Windows**, the server opens its own window. `mg serve` reads the logs
  in `logs` and asks the server which module is running. A server can answer
  on the port even if the module failed to load. The terminal accepts
  `/restart` and `/quit`. It also accepts `exit` and `quit` to stop the
  server. It cannot send console commands.
- **Restart and stop.** On either system, `/restart` starts the server
  again, and `/quit` and Ctrl+C stop it. Moonglow sends `exit` on Linux and
  asks the server window to close on Windows. If it has to end the Windows
  process, the command warns you that the server may have lost its last log
  or database writes.
- **Until.** `--until TEXT` stops the server at the first log line with that
  text. `--timeout SECONDS` stops it after that time. It is a failure if
  `--until` was not seen. `--restart-on-change` restarts the server when the
  module's file (or folder) changes.
- **NWNX.** A module whose project file uses NWNX (`[nwnx] use = true` and a
  `home`: [the project file](03-modules.md#the-project-file-moonglowtoml))
  is served with NWNX. See [NWNX](#nwnx) below. `--nwnx DIR` uses that
  folder's NWNX whatever the project says, and `--no-nwnx` runs without
  NWNX. `--env FILE` adds a file of `NAME=value` lines to the server's
  environment. They come after the project's lines and win. `--preload
  LIBRARY` loads a library into the server (`LD_PRELOAD`, on Linux), beside
  the project's NWNX. Pass extra server options after `--`, for example
  `-- -maxclients 4 -servervault 1`. To list the server, use `--public`.
  Moonglow refuses `-publicserver` after `--`, and on Windows also
  `-module`, `-userdirectory`, and `-port` there.
- **`--json`** prints each of these as a line of JSON. The `event` is
  `started`, `passwords`, `ready`, `log`, `marker`, `console`, `engine`,
  `note`, `changed`, or `ended`. The last has `how` it ended and whether it
  `failed`, as `mg watch --serve` ends too. On Linux a `ready` event can
  come from a console line read during shutdown. On Windows the server must
  still be running to confirm `ready`. There are no `console` events on
  Windows.

### NWNX

[NWNX](https://github.com/nwnxee/unified) loads into `nwserver` alone, on
Linux, through the loader's `LD_PRELOAD`. A project that uses NWNX says so
in its project file. Then every server that Moonglow runs for the module
loads it: `mg serve`, `mg test`, `mg watch --serve`, and Test Module's
[local server](09-build-and-test.md#test-module-with-nwnx):

```toml
# moonglow.toml, the team's
[nwnx]
use = true
env = "dev/nwnx.env"        # NAME=value lines, from the project's root

# .moonglow/user.toml, yours
[nwnx]
home = "~/.local/opt/nwnx/current"   # Binaries/ and NWScript/
```

- **Who runs it.** `use = true` turns NWNX on for every builder who has a
  `home`. The team's file gives a default, and your file wins. `use = false`
  in your own file turns it off for you. `--nwnx DIR` takes that folder
  whatever the files say (with the project's `env`). `--no-nwnx` runs
  without NWNX.
- **What the server gets.**
  `LD_PRELOAD=<home>/Binaries/NWNX_Core.so` and
  `NWNX_CORE_LOAD_PATH=<home>/Binaries`, or the env file's own
  `NWNX_CORE_LOAD_PATH` made whole from the project's root. Then come the
  env file's lines, then the `--env` lines. A relative
  `NWNX_CORE_LOAD_PATH` in the `--env` lines is from the current folder.
  Nothing of your own environment reaches a server that Moonglow starts,
  with or without NWNX, except `PATH`, `HOME`, the user, language, time
  zone, and temporary folder. So a shell setting (such as an NWNX
  `LD_PRELOAD`, an NWNX setting, or a webhook address) does not load or post
  from a test. Give what the server needs with `--env`. That is by design,
  and it stays so. A server's environment is that short list, the project's
  NWNX, `--env`, and `--preload`, and nothing else. Nothing is written into
  the project. A `--preload` of NWNX's own core is the same core, and another
  library is preloaded beside it. The core of another NWNX is refused. Pass
  `--no-nwnx` to preload it alone. With `--no-nwnx` (or no NWNX), a preloaded
  library is only a library. NWNX's checks are made where an `NWNX_Core.so`
  is preloaded, the project's or one that you give. A project with no NWNX of
  its own, given an `NWNX_Core.so` in an NWNX's `Binaries` folder with
  `--preload` (or an `--env` `LD_PRELOAD` line), runs that NWNX as `--nwnx`
  with its folder does, checking its scripts, plugins, and build with NWNX
  on. `--env FILE --preload ~/nwnx/Binaries/NWNX_Core.so` is the same as
  `--env FILE --nwnx ~/nwnx`.
- **Checked before the start.** An error stops the start, and a warning does
  not. It is an error if the home, `NWNX_Core.so`, or the env file is
  missing, or if a plugin that the env file or `--env` switches on
  (`NWNX_<PLUGIN>_SKIP=n`) lacks its `NWNX_<Plugin>.so` in `Binaries`. A
  plugin that the module's scripts include and the settings skip is a
  warning that names it and says how many scripts include it. The command
  reads an include's plugin (`#include "nwnx_store"`) from the include's own
  `NWNX_Store` constant. The settings skip a plugin with
  `NWNX_CORE_SKIP_ALL=y` without its `_SKIP=n`, or with its own `_SKIP=y`.
  `NWNX_OPTIMIZATIONS_CACHE_SCRIPTS` is a warning while scripts are replaced
  as the server runs (`mg watch --serve`, Test Module). With it, scripts keep
  their first version, so `development/` and `NWNX_Util_AddScript` do not
  replace them. With NWNX off (or not on Linux), scripts that include an NWNX
  include or call `NWNXCall` are a warning, because those calls return
  nothing.
- **Checked as it runs.** NWNX's game build is compiled into it as numbers,
  so the command cannot read it from NWNX's files. The server's first lines
  tell it (`Starting NWNX 8193.37-17`, `Build: 8193.37-17`). NWNX made for
  another game build is then an error, and NWNX stops the server itself.
  Another revision of the same build is a warning. It is an error if the
  loader reports that it could not preload the core, or if a server loaded
  its module without ever saying `Starting NWNX`. Another library that the
  loader could not preload is a warning. On these errors, the command stops
  the server, which ran without NWNX, and the run fails. A plugin that NWNX
  failed to load is a warning.
- **Linux only.** On Windows and macOS, a project with `use = true` runs its
  server without NWNX, and the command says so.

## Testing scripts in the server

`mg test MODULE` runs the module's scripts named `test_*` (each with a
`main()`) in the server, and reports what they assert. A test includes
`mg_test`, which Moonglow provides and `mg test --include` prints. A module
with its own `mg_test.nss` keeps its own:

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
| `AssertEqualInt`, `AssertEqualString`, `AssertEqualFloat(…, fWithin)` | Pass if the two values are equal. A failure says what the test got and expected. |
| `AssertValid(oObject, sName)` | Passes if the object is valid. |
| `Pass(sName)`, `Fail(sName, sDetail = "")` | Gives a result of your own. |
| `Describe(sGroup)` | Names the group of the results after it. |
| `TestPending()` | Says that one more part of the test asserts later. Call it in `main()`, once for each part. |
| `TestFinished()` | Says that the test, or one of its parts, has made its last assertion. |

- **Your module is not changed.** The tests run in a copy in a scratch
  folder. By default, `mg test` reuses a folder under `runs/test` in the
  same Moonglow data folder as `mg serve`, and concurrent tests get separate
  folders. In the copy, a driver becomes the OnModuleLoad script, and your
  scripts run as they are. In the copy, a script is compiled if it has no
  compiled script, or if it changed since `mg compile` or the window last
  compiled it. The run names the scripts whose compiled script in your module differs
  from what their source compiles to now (changed since, or made by another
  compiler). `mg compile` compiles them there. The scratch folder links your
  `development` folder as that of `mg serve` does (no link with
  `--no-development`), so the tests' server finds what is there first. A
  script that does not compile now runs with its compiled script, and the
  run says so. A script with no compiled script stops the run, as does a test
  that does not compile. Each test starts as its own event, half a second
  after the module's own OnModuleLoad script, which also runs. A test that
  runs out of instructions or is missing is an error that stops no other
  test. So is a test that stops inside its `main()`, for example on a
  division by nothing or a function that the server lacks (an NWNX function
  without NWNX). In the copy, each test says when its `main()` returns. A
  test that never says so did not run to its end, whatever it asserted. A
  test that ran to its end and asserted nothing passes, with a note that it
  made no assertion.
- `--filter TEXT` runs the tests with that text in their name (`*` for any
  run of characters). `--tests FOLDER` adds a folder's scripts to the copy.
  `--settle SECONDS` waits after the last test for later assertions
  (`DelayCommand`). The run stops sooner when each test says that it is
  finished (see below). `--timeout SECONDS` (120) gives up after that time.
- The result is one line per test, the failures with what the test got and
  expected, and a failing exit status if a test failed or did not run to its
  end. `--json` gives the same as fields (`tests`, each with its `cases`).
  `--junit FILE` writes a JUnit report. `--log` prints the server's log
  meanwhile.
- `--driver none` puts nothing into the copy. The module runs its tests
  itself (from NWNX's start script, for example) and calls `TestsDone()`.
- `--dir`, `--env`, `--preload`, `--nwnx`, `--no-nwnx`, and the arguments
  after `--` work as for `mg serve`. The tests run with the project's
  [NWNX](#nwnx), read from the module that you name (not the copy). Your own
  NWN folder is refused as `--dir`, before anything is written there.

**Stop when the tests are finished.** The server cannot see what a test has
queued, so a test must say when it has made its last assertion. Call
`TestFinished()` at the end of `main()`. For each part that asserts later
(such as each walker that you send off), call `TestPending()` in `main()`,
and call `TestFinished()` when that part has made its last assertion:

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
`TestFinished()` once, plus once for each `TestPending()`. When each test is
finished, the run stops without waiting for `--settle`. A test that does not
call `TestFinished()` is waited for until `--settle` runs out, as before, so
that no late assertion is lost. A part still pending when `--settle` runs
out fails its test (the case `TestFinished()`). An assertion after a test is
finished fails, because the run may have stopped before it. A module with
its own older `mg_test.nss` keeps the full wait.

The include writes its format 3 (`MG_TEST_FORMAT`) to the log:
`MG_TEST PASS name` and `MG_TEST FAIL name :: detail`. An assertion can be
made after its test's `main()` returns, in a `DelayCommand` or an
`AssignCommand` inside one. It names its test first:
`MG_TEST FAIL [test_name] name :: detail`. The server still runs it as the
test that queued it, and the result reports it under that test, after other
tests have run (in `--json`, the case has `"delayed": true`). `Describe()`
holds only for the test that called it, including its delayed assertions.
Format 3 adds `MG_TEST PENDING test_name` and `MG_TEST FINISHED test_name`.
Under `--driver none`, the lines name no test, as in format 1. What is
asserted while no test runs goes under "(outside a test)".

## The machine's locks (`mg lock`)

`mg lock` runs a command while holding one of the locks by which Moonglow's
tests, scripts, and other tools on the machine take turns. The full
protocol is in the source tree's `docs/locks.md`:

```sh
mg lock hold quiet -- ./measure.sh        # the machine to itself: a timing run
mg lock share quiet -- ./build-all.sh     # an ordinary heavy run
mg lock hold display -- ./drive-client.sh # the off-screen display
mg lock hold gpu -- ./render.sh           # one GPU slot
mg lock share --file ~/work/library.lock --name library -- ./render.sh
```

- **`hold quiet`** waits for the other heavy runs to end, and keeps new ones
  out while its command runs. **`share quiet`** runs beside the others, and
  waits while a quiet run holds the machine.
- **`hold display`** takes the off-screen display that the game client and
  Aurora are driven on. It shares the quiet lock first.
- **`hold gpu`** shares the quiet lock, then reserves one GPU slot for the
  command. The default is four slots. To change the limit, set
  `MG_TEST_GPUS` to the same positive number for every run. A nested
  `hold gpu` uses the same slot, so run one GPU job at a time inside it. If
  you need the display, take it first. If the slot files are unavailable,
  the command does not start.
- **`--file PATH --name NAME`** takes any lock file, shared or alone. The
  name gives its place in the lock order: quiet, display, rules, plugin,
  library, gpu. A name of your own needs `--after` one of those. A lock
  taken under a later one is refused, and a shared lock never becomes a held
  one. Take the earlier lock outside.
- **Another program's lock file** is only read. The command writes nothing
  into it and does not make it. `--holder-line` writes who holds it
  (`PID 1234, started 09:12:05, ...`) into a file of your own.
- **Waiting.** `mg lock` waits while the lock is held, saying who holds it on
  standard error, up to `MOONGLOW_LOCK_WAIT` seconds (30 minutes by
  default). `--wait SECONDS` sets the wait for this run, and 0 refuses at
  once. After the wait, it runs nothing and exits with status 2.
- **What the command is told.** It is told what is held
  (`MOONGLOW_LOCKS_HELD`), so a `mg lock` or a test run inside it does not
  wait for its own parent.
- **How long the lock lasts.** On Linux and macOS, as long as the command and
  any child that keeps the lock descriptors open. On Windows, `mg lock` holds
  the locks until the command exits. The command's exit status is that of
  `mg lock`.

## Following a project as you edit

`mg watch PROJECT` follows a module kept as files (a nasher project or a
module folder) and takes up each change as you save it:

| What changed | What happens |
| --- | --- |
| A script | It and the scripts that include it are compiled and put into the development folder. |
| A blueprint (`ut*`) or a conversation | It is put into the development folder as it is. |
| Anything else (a 2DA, an area, `module.ifo`), or a file taken away | The module is built again. With `--serve`, the server restarts on it. |
| The project's own talk table (its `<name>.tlk.json` or `.csv`) | The same. A restarted server has the table made again from this file. |

A running server takes up what is in its `development` folder at the next
use, without a restart, for example the next time the script runs, or the next creature
made from the blueprint. It reads 2DAs, areas, and the module's own settings
only at its start.

- `--dev-dir FOLDER` is the development folder to write into. Moonglow keeps
  a list there (`.mg-watch`) of what it wrote. It removes those files when
  the module is built again, because the module then has them. It leaves
  your files alone.
- The project is read once, at the start. After that, the system says which
  files changed. Where it cannot (on a network share, for example), the
  command checks the files' times and sizes a few times a second. Only those
  files are read again, as the window reads files changed outside Moonglow.
  The whole project is read again only where that settles something:
  `nasher.cfg` changed, an area was added or removed, or `module.ifo`
  changed. (Its area list is filled as nasher fills it.)
- `--target NAME` follows that nasher project target, as
  `mg build --target` builds it. The default is the target that packs a
  module.
- `--mod FILE` builds the module to a file, at the start and after every
  change, with every script compiled.
- `--test` runs the module's `test_*` scripts as
  [`mg test`](#testing-scripts-in-the-server) does, in their own server on a
  copy, at the start and after each change taken up, and prints their results
  (a `tested` event with `--json`, with the fields of `mg test`). The tests
  compile with Moonglow's `mg_test` if the module has none of its own. A
  change that does not compile runs no tests. `--test-filter TEXT` runs only
  the tests with that text in their name, as `mg test --filter` does. With
  `--serve`, the tests have their server and the served module its own.
  Ctrl+C during a test run stops the tests' server and ends the command, as
  Ctrl+C does at all other times.
- `--ndb` also makes each compiled script's debug file (`.ndb`) for the
  game's script debugger, puts it beside the compiled script, and builds it
  into the module.
- `--serve` also runs the module in the server, as `mg serve` does, on a
  scratch user directory. By default, `--serve` uses the same `runs/serve`
  folders as `mg serve`, and `--test` uses `runs/test` as `mg test` does. The
  served module's `development` folder is the one that the command writes
  into, a folder of its own, not a link to yours. With `--dev-dir` elsewhere,
  the server has the link to yours, as `mg serve` gives it, and none with
  `--no-development`. `--dir`, `--port`, `--player-password`,
  `--dm-password`, `--admin-password`, `--env`, `--preload`, and the
  arguments after `--` work as for `mg serve`, as does what you type. Your
  own NWN folder is refused as `--dir`, before anything is written there.
  Passwords that you do not give are random. The player and DM passwords are
  printed when the server starts (a `passwords` event with `--json`), as
  `mg serve` prints them. A restarted server keeps its port and passwords, so
  a DM who has joined keeps theirs. These options are refused without
  `--serve`.
- A script that does not compile is reported with its line, and nothing is put
  out for it, so the server keeps what it has. A compile warning is said once,
  with how many scripts met it (`warnings` in the JSON). An example is a
  function's return type declared one way and defined another, as `mg compile`
  says it.
- `--json` prints each of these as a line of JSON (`watching`, `synced`,
  `rebuilt`, `tested`, and with `--serve` the server's events).

## Strings by name

A project that makes its rules from data needs talk-table numbers that never
change. A number saved in a character or item must not come to mean another
text. `mg tlk-alloc TABLE.tlk --from NAMES.toml` writes a custom talk table
from strings kept by name:

```toml
[feat.cleave]
name = "Great Cleave"
desc = "A follow-up attack after a kill."

[voice]
greeting = { text = "Well met.", sound = "vs_greet", sound_length = 1.2 }
farewell = { text = "Farewell, sir.", feminine = "Farewell, my lady." }
```

- A key is its groups and name, with dots (`feat.cleave.name`). The names
  file is `.toml` or `.json`. New keys take lines in the file's order.
- **Feminine text:** the game shows a female character the line of the
  feminine table (`TABLEf.tlk`). If there is one, a key's line there is its
  text, or its `feminine` text if it has one. A key with a `feminine` text
  makes the feminine table beside the table, if there is none.
- **The map** (`NAMES.strrefs.json`, or `--map FILE`) says which table line
  each key has. Keep it with the project. A new key gets the next line that
  was never anyone's. The command starts from `--start` and skips lines with
  someone else's text. A removed key keeps its line reserved, with its last
  text in the table, and gets it back if you name it again. So a number saved
  in a character or item still shows what it said, not an empty line.
- `--constants FILE.nss` writes the keys as constants with the game's numbers
  (`const int STRREF_FEAT_CLEAVE_NAME = 16777217;`). `--prefix` changes
  `STRREF_`. `--constants FILE.json` writes them as JSON.
- `--check` writes nothing, and fails unless the table, map, and constants are
  as the command would write them, so a build can refuse a names file that was
  changed and not run. `--against OLDER.json` fails if a key has another line
  than in an older map (the main branch's).
- **The project's lines for typed text** (`[talk] lines` and `[talk.builders]`
  of its `moonglow.toml`: [Text typed into the talk
  table](03-modules.md#text-typed-into-the-talk-table)): new keys skip these
  lines, so a key and a text typed in the window never share a line. The
  project is the one with a `moonglow.toml` in the names file's folder or a
  folder above it, or that of `--project DIR`. `--json` lists the skipped
  lines (`typed_lines`). A key that has a line keeps it.

## JSON output

With `--json`, every command prints one JSON object on standard output and
nothing on standard error, for scripts, build pipelines, and tools, including
an AI assistant's tools:
- **The result:** the command's result, as fields. `mg find` gives a `found`
  list (each with `kind`, `type`, `resref`, `tag`, `name`, and for placed
  objects `area`, `index`, and `position`). `mg verify` gives `errors`,
  `warnings`, `missing`, `findings`, and `unused`. An unused resource has its
  `resource`, its files' `names`, and `files` (`both`, `compiled`, or `source`
  for a script, and null otherwise). A finding's `fix` is null, or the offered
  fix: its `label` and `command`, an edit file that `mg apply` takes. With
  `--fix`, `fixes` lists those `made` and `refused`. `mg plugin test` gives
  `tests` (each with `file`, `name`, `passed`, `problems`, and `notes`),
  `passed`, `failed`, and `noted` (how many passed with notes). `mg refs`
  gives `uses`, `script_strings`, `tables` (each with `table` and `at`), and
  `marked`. `mg used` gives `scripts`, `conversations`, `blueprints`, and
  `file`. `mg compile` gives `scripts` (how many were compiled), `unchanged`
  (how many were skipped), `failed`, `errors` (each with `script`, `line`, and
  `message`), and `warnings`. Each warning is given once, however many scripts
  met it, with `script`, `line`, `message`, and `scripts` (how many). One
  warning is a function's return type declared one way and defined another, as
  in the base game's `x2_inc_cutscene`, which compiles as in Aurora. Another is
  an include's own `main` that Aurora compiles in place of the script's. See
  [Scripts](07-scripts.md). Other commands give their results the same way.
- **Notes:** warnings and summaries, which otherwise go to standard error, are
  in `notes`.
- **Errors:** a failed command prints `{"error": "…"}` and exits with an
  error. `mg verify` prints its result and exits with an error if it found
  errors.
- **What does not change:** `mg gff` prints the GFF's JSON as without `--json`
  (the same values, with floats in serde's notation) and nothing else. Its
  notes go to standard error in both cases, so the output reads back as the
  GFF. `mg cat` gives the resource's `text`, or its bytes as `hex`. `mg lsp`
  already speaks JSON and refuses `--json`.

```text
mg --json verify mymodule.mod | jq '.findings[] | select(.severity == "error")'
```

## nasher projects

| Command | Does |
| --- | --- |
| `mg init MODULE DIR` | Puts a module into a nasher project in `DIR`. Its resources become source files, with a `nasher.cfg` like the one that `nasher init` writes. |
| `mg update-project MODULE [DIR] [--base PACKED]` | Takes a module or hak saved in another editor (Aurora) back into its nasher project, as `nasher unpack --removeDeleted` does. For a hak, you can omit `DIR`. The command then uses the source that `[haks]` links the hak to, in the `moonglow.toml` of the current folder or the nearest folder above it ([A hak's source](03-modules.md#a-haks-source)). Only files whose contents changed are written. New resources go where `nasher.cfg`'s rules put them, and files of resources that the module no longer has are deleted. `--target` picks the target. By default, it is the target whose file has MODULE's name (for a module where none does, the target that packs a module). `--base` gives the module as packed for the editor, so only what the editor changed (added, changed, or deleted) is taken, and files changed in the project since (a script edit, a pull) are kept. Without it, the project becomes the module. Compiled scripts (`.ncs`, `.ndb`) are never taken, and those that the project keeps among its sources stay. After ALFA's fork. |
| `mg build DIR` | Compiles the project's scripts and packs the module, as `nasher pack` does (`--target`, `-o OUT`). It compiles the scripts changed since last compiled, as `mg compile` does. A project keeps no compiled scripts, so that is all of them, unless it keeps some among its sources. `--ndb` also makes each script's debug file (`.ndb`), packed with it. `--no-compile` packs without compiling (see below). A `--target` that packs a talk table (a `.tlk`) makes it from its `<name>.tlk.json` byte for byte, as nasher has `nwn_tlk` make it. If the project file says `[pack] compile_models = true` ([Modules](03-modules.md#the-project-file-moonglowtoml)), text models go in compiled, each against its supermodel from the project, its haks, or the game. Those that cannot be compiled are named. |
| `mg merge-claims BASE OURS THEIRS` | Merges two copies of a project's [claims table](03-modules.md#claimed-areas), both made from BASE, area by area, and writes over OURS (`-o FILE` writes elsewhere). It takes what one side changed of an area's row. New areas of both sides are kept, theirs after ours, numbered on. An area that both sides changed differently is a conflict, which fails and writes nothing, unless you give `--prefer ours` or `--prefer theirs`. Git runs it as its merge driver: see [Merging in git](03-modules.md#merging-in-git). |
| `mg merge-gff BASE OURS THEIRS` | Merges two copies of a GFF resource (an area, `module.ifo`, a blueprint), both made from BASE. Each copy can be a GFF, or nasher's JSON or NWNT of one. It writes over OURS (`-o FILE` writes elsewhere). `--project DIR` names the nasher project whose float places and codepage the text uses, if the project is not above the file. Placed objects merge by object. The area list merges as a union. Variables merge by name and type, inventories by item, and localized strings by language. A list's order merges in sequence. In a conversation, our line numbers are kept and their additions numbered after ours. Original lines are checked by parent, full text, and speaker even when the line counts agree. Text-only edits can merge by number when the links and other line fields stay the same. Reusing another original line's complete text and speaker can signal a move across branches. Replacing a line in place with new wording can be indistinguishable from rewriting it, so check its translations. If it succeeds, both sides’ additions stay even with `--prefer`. A `/(lines)` conflict takes one side’s lines and links together. Two different changes to one value are a conflict. On a conflict, the command fails, names each by its path, and leaves OURS as it was, unless you give `--prefer ours` or `--prefer theirs`. Beside the file (the `--path` file, or else OURS), it also writes `NAME.conflicts`, with the edits that make OURS the merge, for `mg apply`. It holds what merged, then their side of each conflict. Each edit's `note` says which of these it is (`conflict_file` in the JSON, and each conflict's `edits`). Git runs it as its merge driver: see [Merging in git](03-modules.md#merging-in-git). |

`mg build` fails if a script does not compile, which suits a build pipeline:
- `--keep-going` packs the module anyway.
- `--target` picks another target from `nasher.cfg`.
- `-o` writes the module somewhere other than the target's file.
- `--no-compile` packs the sources as they are, as `nasher pack --noCompile`
  does. No script is compiled, and no game installation is necessary. The
  compiled scripts that the project keeps among its sources go in as they are.
  One warning counts the scripts that go in without a compiled script
  ("warning: 3 scripts go in without a compiled script"). Text models go in as
  text. This suits a pipeline whose module is compiled elsewhere, or a machine
  without the game. You cannot use it with `--keep-going` or `--ndb`.

`mg build` needs the game for `nwscript.nss` and the includes (`--root` or
`NWN_ROOT`), except with `--no-compile`.

## NWScript in other editors

`mg lsp` is an NWScript language server. It gives VS Code, Neovim, Emacs,
Helix, and other Language Server Protocol editors the same help as
Moonglow's script editor:
- errors as you type, from the game's own compiler
- go to definition, find references, and rename (across the workspace)
- hover (a declaration and its comment)
- completion
- the outline of each script

The server searches for scripts in this order.

1. Files open in the editor.
2. The `.nss` files under the workspace folder the editor gives `mg lsp`,
   including a nasher project's `src` folder. The search skips subfolders named
   `target` and those whose names start with a dot.
3. The game's scripts.

It finds the game as `mg` does (`--root`, `NWN_ROOT`, or Steam's folder).
Without the game, it still works, but without `nwscript.nss` or the game's
includes. Definitions in game scripts open read-only copies, kept in your cache
folder.

It reads scripts in the codepage that the game reads their text in. That is
the codepage of your user folder's `settings.tml` (its codepage, or else its language's, such
as Windows-1250 for Polish), or else Windows-1252. `mg lsp --codepage cp1250`
names the codepage. `mg lsp --module PATH` reads scripts by that module's own
`encoding.2da` table (in its haks), if it has one. Open files arrive as the
editor read them, so set the editor to the same codepage for `.nss` files.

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

  If your nasher project is inside a larger repository, Helix can use the
  entire repository as the workspace. To search only the project, add
  `roots = ["nasher.cfg"]` under `[[language]]`.

- **VS Code**: use an extension that starts a language server for a file type,
  for example a generic "LSP client" extension. In it, set the command for
  `.nss` to `mg lsp`.

