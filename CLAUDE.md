# Moonglow Toolset

A from-scratch, cross-platform (Linux, Windows, macOS) reimplementation of the
Neverwinter Nights: Enhanced Edition Aurora Toolset in Rust (egui UI, wgpu
renderer), licensed GPL-3.0. The architecture and the record of the phases are in
`docs/PLAN.md` (what is open: `docs/deferred.md`); the Aurora parity checklist is
`docs/parity/aurora-ui-inventory.md`.

## Commands

**While editing**, check the changed package and run the smallest test that
would catch the regression. Examples from the workspace root follow.

```sh
cargo check -p mg-preview
cargo test -p mg-preview --lib
cargo test -p mg-search --lib tests::tiers_go_exact_prefix_word_start_substring -- --exact
cargo test -p mg-nui-preview --lib
cargo test -p mg-ui --test app quick_open::a_resource_is_opened_by_its_name -- --exact
cargo test -p mg --no-default-features --test cli
```

The last command is for CLI work outside NUI preview. It leaves out the
render and layout cases. Run `cargo test -p mg --test cli` with normal
features for preview work and before submitting a CLI change.

Run CLI tests with different feature sets one at a time in a checkout.
They share the `target/debug/mg` executable. A build without default features
can replace it while another test needs `nui render` or `nui layout`.
For concurrent runs, set a separate `CARGO_TARGET_DIR` as well as
`MOONGLOW_TEST_OUTPUT` for each build.

For a focused editor test, you can turn off optimization and debug info
for `mg-ui` alone. This can shorten a rebuild but slow down a full UI run.
Leave the default test stack in place.

```sh
cargo --config profile.test.package.mg-ui.opt-level=0 --config profile.test.package.mg-ui.debug=0 test -p mg-ui --test app properties_panel::a_change_applies_at_once_and_undo_takes_it_back -- --exact
```

**Before submitting**, check the packages that use the changed code, including
any with different features. For example, start with
`cargo tree --workspace --invert mg-preview`, then run the relevant package
tests and Clippy checks. Keep the focused test in the submission notes.

```sh
cargo test -p mg-preview -p mg -p mg-ui --lib --bins --tests
cargo fmt --all --check
cargo clippy -p mg-preview -p mg -p mg-ui --all-targets -- -D warnings
```

**For integration**, run the whole suite below with the default features
and profiles, `cargo test --workspace --doc`, and `cargo fmt --all --check`.
`bash tools/ci/clippy.sh` runs all the Clippy checks below plus the separate
no-default-feature checks for the CLI, preview and standalone area scene.
It also checks that the CLI builds without the editor.
Use the full corpus before a release. In CI start investigating the first
failure while the remaining platforms run. Check all results, including the
Windows renderer and DXC checks, before tagging. See
[CI measurements](docs/PLAN.md#ci-measurements).

```sh
cargo test --workspace --exclude mg-corpus-tests --lib --bins --tests   # unit, UI and command-line tests
cargo test -p mg-corpus-tests --release --tests                         # corpus, differential and engine tests (skip without a game install)
MOONGLOW_FULL_CORPUS=1 cargo test -p mg-corpus-tests --release --tests    # the same over the whole install: before a release
cargo clippy --workspace --all-targets          # must be warning-free
cargo clippy -p mg-ui --test screens --test frame_perf --test world_perf --test campaign_perf --test editor_perf --test nui_perf --test desktop_windows   # the tests run by hand, which --all-targets leaves out
cargo clippy -p mg-corpus-tests --test client_render --test client_minimap --test client_nui --test client_audio
cargo fmt                                       # rustfmt.toml: width 100, "Max" heuristics
```

The first two test commands are the whole suite, each test once: a plain
`cargo test --workspace` also runs the corpus tests a second time,
unoptimized, and links the 24 examples (documentation tests, as CI runs
them: `cargo test --workspace --doc`).
The corpus tests' sweeps (every area, model, script, sound, texture and
module of the install) take a sample on an everyday run (under a minute)
and everything with `MOONGLOW_FULL_CORPUS=1` (four minutes), which a
release is tested with: `mg_testkit::sweep` picks, `at_least` scales the
counts a sweep must reach. A new sweep over the install goes through
them. Test files are grouped into a few binaries (`tests/groups/` in
`mg-corpus-tests`, `mg-plugin` and `apps/mg`): a new test file is named
in its group, and one group runs with `--test engine` (a file's tests:
`--test engine engine_tlk`; mg-plugin's seven are `--test plugins`). mg-ui's UI tests are one binary, `--test app`, a file a
subject in `crates/mg-ui/tests/app/` (a new file is named in its
`main.rs`), with the shared set-ups in `app/common.rs` (an area's
window with its 3D view, `area_harness`, which takes the GPU; without
it, its panels, docks and forms alone, `area_ui_harness`). A UI test waits
for the window's own work (`Moonglow::under_way`) with `settle`, or for
what it looks for with a deadline, not for a count of frames: on a busy
machine (CI's) the same work takes more of them. To try the tests on a
loaded machine, run a second copy beside them with
`MOONGLOW_TEST_OUTPUT` set to another folder (`mg_testkit::test_output`):
two runs in one `target/test-output/` empty each other's scratch folders.

Corpus tests read the installed game: `NWN_ROOT` (or the Steam default path)
and neverwinter.nim's tools and nasher as oracles (`NWN_TOOLS_BIN`, default
`~/.local/opt/neverwinter/bin`), plus nwnmdlcomp for models (also found in
`~/Projects/neverblender/tools/bin`), nwn-mdl-spec's conformance suite for the
model compiler (`NWN_MDL_SPEC`, default `~/.local/share/moonglow-oracle/nwn-mdl-spec`)
and Pillow (`python3`) for textures. For exact GFF JSON comparisons, put
nasher 1.2.3 in `NWN_TOOLS_BIN`. A full or required corpus run needs that
version. A sample with nasher 1.1.3 or 1.2.0 through 1.2.2 checks older
projects for reading, saving and packing.
`MOONGLOW_REQUIRE_CORPUS=1` turns skips into failures. `MOONGLOW_HAKS`
(folders, separated as `PATH` is) adds a builder's haks to those the
tests take as installed: the shader test's baseline is 108 of 108 with
`~/Projects/tdod-module/build/hak` (65 stock programs, again over TDoD's
`inc_lighting`, and 43 of its own; tdod-module 83dd5396, 12 December
2026), counted with `MOONGLOW_FULL_CORPUS=1`: an everyday run compiles
one program in three. `MG_TDOD` names that project for the
tests of it (`mg_testkit::builder_project`, the one way to its folder): no default, skipped unset.
`MOONGLOW_USER_HAKS=1` has the shader test read the runner's own `hak/` too, which it leaves alone otherwise.

## Layout

Cargo workspace, layered bottom-up (a crate depends only on crates listed
before it in `docs/PLAN.md` §4): `crates/mg-core` (ResRef, ResType, languages,
LocString, binary helpers), `mg-gff`, `mg-erf`, `mg-key`, `mg-2da`, `mg-tlk`,
... `mg-shader` (the game's `.shd` programs assembled, compiled by glslang
and read into naga modules; Verify's `shader-compile`), ... `mg-edit`
(undoable workspace), `mg-uikit` (the suite's look on egui alone: theme
tokens, metrics, fonts, the drawn icons; `docs/ui-redesign-proposal.md`),
`mg-nui` (NUI windows: the JUI document,
its checks and the generated scripts), `mg-plugin` (the plugin host: manifests
and the sandboxed Luau runtime; the API is documented in
`docs/manual/16-writing-plugins.md` and `17-plugin-api.md`, and
`crates/mg-plugin/tests/examples.rs`, in its `plugins` test binary,
holds those and the examples in `docs/plugins/` to the code), `mg-render` (wgpu renderer), `mg-preview`
(blueprint previews: what a creature, item, placeable or door looks like),
`mg-serve` (runs the game's headless server on a module: `mg serve`,
`mg test`, the engine tests), `mg-search` (Quick Open resource ranking and name filters), `mg-nui-preview`
(the canvas shared by the NUI Creator, `mg nui layout` and `mg nui render`),
`mg-ui` (egui app; UI tests with
`egui_kittest` in `crates/mg-ui/tests`; to look at a window's layout,
render it with `tests/screens.rs`: `cargo test -p mg-ui --test screens --
--ignored` writes PNGs to `target/test-output/screens/`), `mg-testkit` (corpus locator, oracle
tools, engine runner; it re-exports `mg-testkit-gpu`, the GPU hold alone, which a
client of the crates takes by itself) and `mg-corpus-tests` (tests only). Binaries:
`apps/mg` (CLI) and `apps/moonglow` (the GUI). `packaging/` builds the release packages
(AppImage, Flatpak, Windows installer, macOS app; `packaging/README.md`) and
`docs/manual/` is the user manual, also built into the app (Help › User
Manual). `tools/aurora/` holds the Aurora oracle
harness and the form (DFM) decoder; `docs/research/` the research briefs
(EE formats, rendering, tilesets, models, shaders, prior art, builders' pain points).

To drive Aurora (capture what it writes), run it on the off-screen display,
never on the user's desktop: `D=$(tools/aurora/headless.sh start)`, then
`DISPLAY=$D tools/aurora/run-aurora.sh` and `DISPLAY=$D tools/aurora/xdrive.py
shot|click|key|type|windows`; `tools/aurora/headless.sh stop` when done.
Captures that tests compare against go to `~/.local/share/moonglow-oracle/captures/`
(`mg_testkit::aurora_capture!`); like game data, they are not committed.

The game client is the renderer's oracle (`crates/mg-corpus-tests/tests/client_render.rs`,
ignored, on the off-screen display: `DISPLAY=$D cargo test -p mg-corpus-tests --test client_render -- --ignored`).
It starts a scratch module with `+TestNewModule` and screenshots the client's
window. To read what the client actually computes, put a patched copy of the
game's own shader include in the scratch user directory's `override` (as
`light_uniforms_match_the_client` does): no tracing tools needed.
To hear what the client plays (which music and sound files it takes),
`client_audio.rs` runs it with `MG_CLIENT_AUDIO_OUT` set, which has
`run-client.sh` give it OpenAL Soft's `wave` backend: what it plays is
written to a WAV file in the scratch folder, still with no audio device.
Every run that puts a window on the off-screen display (the client, Aurora,
a restart of the display) holds the machine's display lock first
(`docs/locks.md`; `tools/locks.sh`, which the scripts source): by hand,
`tools/locks.sh hold display -- CMD...` around anything you drive, and
a holder exports `MOONGLOW_LOCKS_HELD=display` so what it starts does not
wait for it. A wait is on stderr (`MOONGLOW_LOCK_WAIT=SECONDS`, 0 refuses).
Take the lock first, then start or check the display inside the hold
(`headless.sh start` there gives `DISPLAY`): never read `DISPLAY` before
the hold, since the holder before you may restart the display.
A run that measures time (frames, a soak) holds the machine's quiet lock
alone, `tools/locks.sh hold quiet -- CMD...`, and the ordinary heavy runs
wait for it: test binaries share it themselves (their first GPU or display
hold, `mg_testkit::nwn_root`), a heavy run by hand shares it with
`tools/locks.sh share quiet -- CMD...`. The order is the quiet lock, the
display, a GPU slot.
Reading the client's own code (`nm`, `objdump` on the unstripped
`nwmain-linux`) is a last resort, by the owner's word: only once its
pictures, patched includes, scripts, shims and runs made to tell the
causes apart have all failed to settle a question, and what it shows is
then confirmed by running the client.

## Documents

`docs/` is an Open Knowledge Format (OKF v0.2) bundle (the user-level `okf`
skill): start at `docs/index.md`. Every document opens with frontmatter
(`type`, `title`, `description`, `generated`, `sources`...), and `okf lint
docs --links` stays clean. After adding or changing one: `okf index docs`
and an entry in `docs/log.md`. Manual chapters carry frontmatter too; the
app shows them without it (`mg-ui/src/manual.rs`, whose tests require it).
The two generated documents get theirs from their generators
(`tools/aurora/uiinv/gen.py`, after `inputs.py` has made its inputs from the
installed game; `crates/mg-corpus-tests/examples/observed_schema.rs`).

## Rules

- **Finish what was asked; defer only for a reason.** Work is deferred
  (left undone and filed in `docs/deferred.md`) only when doing it would
  have real unintended consequences, or would go beyond what was asked
  (over-implementing it). Edge cases, tests, the manual, a sibling
  view that needs the same change, and checks that can be run on this
  machine are part of the work, not entries. What can't be done or
  checked here (a builder's files, a Windows machine, an answer) is
  said in the report and filed as waiting on it. An entry says which
  reason it was deferred for.
- **Never write to the real NWN user folder** (`~/.local/share/Neverwinter
  Nights`) or the game install. Engine tests use scratch user directories under
  `target/test-output/` (`mg_testkit::engine`); the Aurora oracle runs in its
  own Wine prefix and user directory (`tools/aurora/run-aurora.sh`, state in
  `~/.local/share/moonglow-oracle`).
- **Run the game client only through `tools/nwclient/run-client.sh
  SCRATCH`**, on the off-screen display: a bubblewrap sandbox with a
  read-only system, Steam hidden (no Steam API, presence or cloud sync), no
  network, D-Bus or audio, and only SCRATCH writable (its user directory is
  SCRATCH/user). It refuses any display but the running off-screen
  session's (`tools/aurora/headless.sh check`; it never takes :0, which is
  the desktop's or, on a machine without one, reserved),
  as `run-aurora.sh` does.
- **Test servers stay private.** Run `nwserver` only through
  `mg_serve::Server::start` with its defaults (which
  `mg_testkit::engine::run_server`, `mg serve` and `mg test` do): it passes
  `-publicserver 0` and random passwords; without them the server registers
  on Beamdog's public server list under the user's IP. Only a user's own
  `mg serve --public` lists one.
- **Game data is never committed.** Tests read the user's install; fixtures in
  the repo contain only data we author.
- **Lossless editing.** Readers keep everything (unknown GFF fields, duplicate
  labels, odd entries) and typed layers edit the raw tree in place, so an
  untouched file round-trips.
- **Tests that open a GPU device call `mg_testkit::gpu::hold()` first**, so a
  test binary has a few devices open at a time (4; `MG_TEST_GPUS` sets how
  many, 1 for one at a time), and the machine too: each test also takes one
  of that many slot files (`docs/locks.md`), so test runs at once keep to the
  same few. A test that runs the client or uses the display takes the display
  lock first (`mg_testkit::display::hold()`; the client tests'
  `common::gpu_after_display()` is both in order): display, then GPU, never
  the reverse (it panics otherwise). A test that changes what every render
  does (`mg_render::guard::fail_on`) calls `gpu::alone()` to exclude other
  GPU tests in its process. It still takes one machine slot. Process-wide
  state a window reads is the window's own, or other tests' windows take it.
- **Something that looks wrong in a view is reproduced as a picture
  before it is fixed.** Render the view itself and look at it, before
  and after the change: `crates/mg-ui/tests/screens.rs` for the window;
  for an area's view, a harness with a GPU render state, as
  `area_harness` in `crates/mg-ui/tests/app/common.rs` sets one up; with the
  builder's module and user directory where they are on this machine. A
  simulation of the arithmetic is not the picture: spikes across an
  area's view took three releases because the projection was simulated,
  and the cause was in how the outline was drawn.
- **Parsers never panic on bad input**: bounds-checked reads
  (`mg_core::bin::Reader`), errors with context, and a truncation test per
  format.
- Every format and feature lands with tests at the lowest tier that catches its
  regressions (unit, corpus round-trip, differential against neverwinter.nim,
  engine run, Aurora comparison); see `docs/PLAN.md` §7.
- Match the behaviour of the game engine and Aurora, not of other tools. When
  an oracle tool disagrees, settle it in the engine (`tests/engine_*.rs`) and
  record the divergence where the comparison skips it. Known ones:
  `nwn_gff` keeps fields in hash order and cannot read back JSON with an empty
  label (BioWare palettes have one); `nwn_twoda` drops `""` cells (the engine
  reads them as empty cells in place) and crashes on tables with no non-empty
  rows; `nwn_script_comp` 2.3.1 refuses a function declared with one return
  type and defined with another, which Aurora compiles (Moonglow patches its
  vendored compiler and warns): `--test scripts` allows exactly the scripts
  that warn of it.
- **Interface text follows [the style guide](docs/style-guide.md)**:
  title case for titles, headings, tabs, menus and buttons, sentence case
  for labels, tooltips and messages; a tooltip one short sentence, no
  semicolons; American English.
- Moonglow is GPL-3.0: GPL code (the official NWScript compiler, GPL crates)
  may be built in. Game assets, including Beamdog's shaders, are only ever
  loaded from the user's install.
- The renderer is wgpu. The 3D views are drawn with the game's own shaders
  by default (the Shaders switch; `mg-shader`, loaded from the user's
  install), and with Moonglow's own WGSL shaders, approximating EE's
  lighting, where it is off or a program fails. Shiny water is the game's
  `fswater` too, given copies of the picture drawn so far
  (`docs/framebuffer-proposal.md`; the shaders proposal's M5 had kept it
  Moonglow's). Every view and preview draws as the area view does, and
  both paths are validated against client screenshots.

Sessions working by a charter follow `~/Projects/moonglow-toolset/.claude/pipelines/` (untracked, private).
