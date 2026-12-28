<p align="center">
  <img src="packaging/icons/moonglow.svg" width="128" height="128" alt="Moonglow Toolset">
</p>

<h1 align="center">Moonglow Toolset</h1>

<p align="center">
  A module toolset for <strong>Neverwinter Nights: Enhanced Edition</strong>, rebuilt from scratch.<br>
  Everything that Aurora does, natively on Linux, Windows, and macOS, and a good deal that Aurora does not do.
</p>

<p align="center">
  <a href="https://github.com/jadzziaa/moonglow-toolset/releases/latest"><img src="https://img.shields.io/github/v/release/jadzziaa/moonglow-toolset?label=release" alt="Latest release"></a>
  <a href="https://github.com/jadzziaa/moonglow-toolset/actions/workflows/ci.yml"><img src="https://github.com/jadzziaa/moonglow-toolset/actions/workflows/ci.yml/badge.svg?branch=develop" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue" alt="License: GPL-3.0"></a>
  <img src="https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-555" alt="Linux, Windows, macOS">
</p>

<p align="center">
  <a href="https://github.com/jadzziaa/moonglow-toolset/releases/latest"><strong>Download</strong></a> ·
  <a href="docs/manual/README.md"><strong>User manual</strong></a> ·
  <a href="docs/manual/14-coming-from-aurora.md"><strong>Coming from Aurora</strong></a>
</p>

![The area view: a district of Neverwinter from the original campaign, with the placeable palette beside it](docs/images/area.jpg)

## What it is

Moonglow is a reimplementation of BioWare's Aurora Toolset. It is written
in Rust, with an [egui](https://github.com/emilk/egui) interface and a
[wgpu](https://wgpu.rs) renderer.
- **It edits what Aurora edits and writes what Aurora writes.** The
  modules that it saves behave the same in the game. Its behavior is
  checked against Aurora itself (run off-screen under Wine), against the
  game's server and client, and against neverwinter.nim's tools.
- **It runs natively** on Linux, Windows, and macOS. It needs no Wine. It
  has no 32-bit memory limits and no `temp0` folder.
- **It never loses data.** It keeps the fields that Aurora does not know.
  It writes back untouched files as they were. It keeps unsaved work in
  recovery copies.

Moonglow contains no game data. It reads the game's files from your
installation. Thus you need Neverwinter Nights: Enhanced Edition.

## Everything Aurora does

Every row of the [parity checklist](docs/parity/checklists.md) is in one
of three states: done, different on purpose, or partly done with the gap
named.

- **Areas:** The area view is drawn with the game's lighting, fog, and
  skyboxes, and checked against the game's screenshots. You can place,
  move, turn, and raise objects. You draw triggers and encounters point by
  point. Find Instance and Adjust Location are there.
- **Terrain:** You can paint with the terrains, crossers, and groups of a
  tileset, and raise and lower. There are tile properties, and you can
  resize and rotate areas. The same strokes give the same tiles as in
  Aurora.
- **Blueprints:** There are standard and custom palettes, an editor for
  every blueprint type, and the blueprint, Creature, and Levelup wizards.
  Item costs and challenge ratings come out as the game computes them.
- **Conversations, scripts, journal, and factions:** There is the
  Conversation Editor with the Script Wizard. There is a script editor
  with Beamdog's own NWScript compiler built in. The output of the
  compiler matches the output of `nwn_script_comp` byte for byte on
  33,196 scripts.
- **Build, verify and test:** Build Module, Verify, and Test Module (F9)
  in the game.

<table>
  <tr>
    <td width="50%"><img src="docs/images/conversation.png" alt="The Conversation Editor with Aribeth's conversation, each line naming its conditions, actions and sounds"></td>
    <td width="50%"><img src="docs/images/creature.jpg" alt="A creature's editor beside its model in the 3D viewer"></td>
  </tr>
  <tr>
    <td align="center">Conversations, with each line's scripts named</td>
    <td align="center">Blueprint editors, and models in 3D</td>
  </tr>
</table>

<a name="and-what-it-doesnt"></a>

## And what it does not

The later work on Moonglow follows what builders have long asked of Aurora
([the survey](docs/research/community_pain_points.md)):
- **Modules in git:** [nasher](https://github.com/squattingmonk/nasher)
  projects open and save in place. Moonglow writes GFF JSON in nasher
  1.2.3's format and reads older projects.
- **Where things are used:** Find References for any script, area,
  conversation, blueprint, or tag. Rename everywhere in one step. Find and
  Replace across the text of a module.
- **Scripts like code:** Go to definition, references, symbol rename, and
  errors while you type. These are also in VS Code, Neovim, and other
  editors through `mg lsp`.
- **Custom content that does not crash:** Verify names, by file and row,
  what makes Aurora fail with an access violation. Changed haks and 2DAs
  reload while you work.
- **Faster building:** snapping, Q and E to turn, and G to drop to the
  ground; prefabs; editing many blueprints together; Update Instances; and
  palettes that search by tag and remember favorites.
- **Conversations out and back:** plain text, CSV (for translators),
  Twine, and Ink.
- **Custom content tools:** a talk-table editor, a hak editor, a tileset
  editor that makes palettes and minimap pictures, and 2DAs shown with the
  hak that each row comes from.
- **Publishing:** NWSync repositories for persistent worlds, and minimaps
  exported as the game draws them.
- **Keys you can change**, with Aurora's own keys as the defaults.
- **Plugins (experimental)** add commands and checks to Verify Module and
  build pipelines. Luau scripts run in a sandbox. [External
  programs](docs/manual/15-plugins.md#external-programs) run with your
  rights and need separate approval. Edits through the API are one step
  of Undo. The [plugin API](docs/plugins/CHANGES.md) may still change.

![The script editor with a script from the original campaign](docs/images/script.png)

## Download

The packages for each system are on the
[releases page](https://github.com/jadzziaa/moonglow-toolset/releases/latest):

| System | Package |
| --- | --- |
| Linux (x86-64) | `Moonglow-<version>-x86_64.AppImage`: Make it executable and run it. It needs glibc 2.35 or newer. |
| Windows 10 and 11 | `Moonglow-<version>-windows-x64-setup.exe` |
| macOS 11 and later | `Moonglow-<version>-macos.dmg` |

Moonglow finds the game where Steam installs it. If the game is in a
different place, choose its folder in Tools › Options › Folders. The
packages are not signed yet. Thus Windows' SmartScreen and macOS'
Gatekeeper ask you before the first run. The release notes tell you how to
allow it.

### Scoop (Windows)

With [Scoop](https://scoop.sh), this repository is the bucket. Then
`scoop update moonglow` follows the releases:

```powershell
scoop bucket add moonglow https://github.com/jadzziaa/moonglow-toolset
scoop install moonglow
```

### Nix

On NixOS, you can run Moonglow directly from this repository:

```sh
nix run github:jadzziaa/moonglow-toolset                 # the GUI
nix shell github:jadzziaa/moonglow-toolset -c mg --help   # the command-line tools
```

The flake builds from source. Thus you get the latest commit on `develop`,
not the last release. With Nix on a different Linux distribution, `mg`
works as it is. But the GUI typically needs a wrapper such as
[nixGL](https://github.com/nix-community/nixGL) to reach your graphics
drivers.

### The command line

Every package includes `mg`, the command-line tools, for build pipelines
and scripts. With `mg`, you can:

- pack and unpack archives;
- convert GFF files to JSON and back;
- verify and build modules;
- find what a module holds;
- rename and replace across a module;
- publish to NWSync;
- and more.

Every command can answer in JSON (`--json`). See
[Command-line tools](docs/manual/11-command-line.md).

## Documentation

- [User manual](docs/manual/README.md). It is also in the app, under
  Help › User Manual (F1). If you know Aurora, start with
  [Coming from Aurora](docs/manual/14-coming-from-aurora.md).
- [Writing plugins](docs/manual/16-writing-plugins.md) and the
  [plugin API reference](docs/manual/17-plugin-api.md), with
  [examples](docs/plugins/README.md).
- [Architecture](docs/PLAN.md): the goals, the architecture, the record of
  the phases, the testing strategy, and the licensing.
- [Packaging](packaging/README.md): how to build the AppImage, the
  Flatpak, the Windows installer, and the macOS app.
- [Findings](docs/findings.md): what building Moonglow taught us about
  NWN:EE that was not documented. For example: item values, challenge
  ratings, the game's fog and lights, and Aurora's terrain painting, and more. Each
  finding is checked against the game, Aurora, or tools, for other
  developers to use.
- [Research notes](docs/research/): EE file formats, rendering, tilesets,
  models, shaders, prior art, and what builders want changed in Aurora.

## Building from source

You need a stable Rust toolchain (1.98 or newer). `rust-toolchain.toml`
selects it with rustup. You also need a C++ compiler for the built-in
script compiler:

- **Linux**: a C++ compiler, `pkg-config`, and the ALSA headers
  (`libasound2-dev` on Debian and Ubuntu, `alsa-lib` on Arch and Fedora).
- **Windows**: the C++ build tools of Visual Studio.
- **macOS**: the Xcode command-line tools.

```sh
cargo run --release -p moonglow          # the GUI
cargo run --release -p mg -- --help      # the command-line tools
```

## Testing

```sh
cargo test --workspace --exclude mg-corpus-tests --lib --bins --tests   # unit, UI and command-line tests
cargo test -p mg-corpus-tests --release --tests                         # corpus, differential and engine tests (skip without a game install)
MOONGLOW_FULL_CORPUS=1 cargo test -p mg-corpus-tests --release --tests    # the same over the whole install: before a release
cargo clippy --workspace --all-targets          # must be warning-free
cargo clippy -p mg-ui --test screens --test frame_perf --test world_perf --test campaign_perf --test editor_perf   # the tests run by hand, which --all-targets leaves out
cargo clippy -p mg-corpus-tests --test client_render --test client_minimap
cargo fmt                                       # rustfmt.toml: width 100
```

Each feature lands with tests at the lowest tier that catches its
regressions:

- **Unit tests.**
- **Round trips** over the files of the installed game.
- **Differential tests** against the tools of
  [neverwinter.nim](https://github.com/niv/neverwinter.nim).
- **Engine runs**: a private `nwserver` and a sandboxed game client.
- **Aurora comparisons**: Aurora runs under Wine, off-screen. Its output is captured for comparison.

The corpus tests read the game installation (`NWN_ROOT`, or the usual
path of Steam). `MOONGLOW_REQUIRE_CORPUS=1` turns their skips into
failures.

## Layout

The repository is a Cargo workspace, layered bottom-up:

| Folder | What |
| --- | --- |
| `crates/mg-core` | ResRef, resource types, languages, localized strings, bounds-checked binary reading, SHA-1 |
| `crates/mg-gff`, `mg-erf`, `mg-key`, `mg-2da`, `mg-tlk`, `mg-set`, `mg-ssf` | the game's file formats, lossless |
| `crates/mg-audio`, `mg-image`, `mg-mdl` | sounds, textures, and models |
| `crates/mg-resman`, `mg-rules` | the game's load order, and its rules from its 2DA tables and talk tables |
| `crates/mg-schema`, `mg-module`, `mg-edit` | typed views of the authored files, the module workspace, and undoable editing |
| `crates/mg-script` | the NWScript compiler and the language support of the editor |
| `crates/mg-nui` | NUI windows: the JUI document, its checks, and the generated scripts |
| `crates/mg-plugin` | plugin manifests, sandboxed Luau scripts and separately approved programs (the examples and the types of the API are in `docs/plugins/`) |
| `crates/mg-tiles`, `mg-area`, `mg-render`, `mg-preview` | tile painting, areas, the renderer, and blueprint previews |
| `crates/mg-ui` | the egui application |
| `apps/moonglow`, `apps/mg` | the GUI and the command-line tools |
| `crates/mg-testkit`, `mg-corpus-tests` | test support, and the corpus, differential, and engine tests |
| `tools/` | the harnesses for Aurora and the game client, and shader tools |
| `packaging/` | release packages |

## License

Moonglow is free software under the [GNU General Public License, version 3](LICENSE).
It includes:

- Beamdog's NWScript compiler (GPL-3.0), as published in neverwinter.nim;
- the Ubuntu Bold font (Ubuntu Font Licence 1.0);
- for plugins, Luau (MIT).

Moonglow only reads game assets, including Beamdog's shaders, from your
installation. It never distributes them. The screenshots show the game's
original campaign as Moonglow draws it.

Neverwinter Nights is a trademark of its owners. Moonglow is not
affiliated with Beamdog or Wizards of the Coast.
