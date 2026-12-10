---
type: Backlog
title: 'Deferred: what was left out, for a decision later'
description: What finished work left undone or unchecked, filed by area of the program (an entry's last words say which report, issue or review it came from), each awaiting a verdict - fix, add or drop; what is settled by decision or design is gathered at the end.
tags: [backlog, deferred, after-parity]
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-10T04:26:14Z }
---

# Deferred: what was left out, for a decision later

What finished work left undone or unchecked, in one place: each entry
awaits a verdict (fix, add, or drop). Work is deferred only when doing
it would have real unintended consequences or would go beyond what was
asked, and the entry says which; what can't be done or checked on the
development machine is filed as waiting on it (`CLAUDE.md`, Rules). The list is filed by area of the program, one entry a gap, in
the section of its area; an entry that came from a builder's report, a
GitHub issue or a review says so in its last words. What was fixed is in
the [log](log.md) and the release notes, what was measured in the game
or Aurora is in the [findings](findings.md), a question asked and not
answered is in the section before the last, and what stays as it is by
decision or by design is in the last section.

Size: S (an hour or two), M (a day or so), L (several days).

## Tests and the build (the [review](test-review.md) of October 2026)

- **Three of the hak saves' job tests skip on Windows:**
  `hak_closing.rs`'s `the_module_s_save_writes_its_haks_as_jobs_then_goes_on`,
  `a_hak_s_job_canceled_stops_what_the_save_was_for` and
  `the_plugins_saved_event_comes_after_the_hak_is_written` hold a hak's
  save under way with a FIFO in the hak, which blocks the job's read
  until the test opens it; Windows has no FIFO, and a file locked there
  fails the read rather than holding it. Holding it on Windows would take
  a gate in the hak save's own code that only tests open, an unintended
  addition to the program for a test's sake; what they test is the same
  code on every system and runs on Linux and macOS (CI too). Deferred for
  that consequence. (S, the review of D19, November 2026)
- **Moonglow Viewer's shader cache across toolset tags:** the libraries
  are 0.0.0 and read the release from the program (`mg_core::release`),
  which the viewer doesn't set, so its compiled-shader cache is named by
  the passes' `FORMAT` alone and no longer starts anew when it moves to a
  newer toolset tag. One line at the viewer's start
  (`mg_core::release::set`, its own version) names it as before. Not
  yet a fault: the viewer is on v2.8.0, whose `mg-shader` names the
  cache by its own version (`CARGO_PKG_VERSION`, 2.8.0), and
  `mg_core::release` is in v2.9.0 and after, so the line can only go in
  with the viewer's move to a newer tag (in its repository, not this
  one). (S, waits on the viewer's next toolset tag)
- **Editor setups:** the manual's Neovim and Helix snippets are untried
  in those editors. On Windows, `mg lsp` is checked only by CI's
  tests. (S) (waits on Neovim and Helix: neither is on the
  development machine, and putting them there is a download)
- **The external compiler with `nwnsc`** (Options › Script Editor):
  its line of arguments (`-q -y -o -n {game} -i {src} -b {out}
  {files}`) is from its documentation, not run, and its messages are
  matched to scripts by their file names and the word "error":
  nwnsc's own wording, not seen, may be missed (the script is then
  said to have made no compiled script). `nwn_script_comp` is tried
  (its bytecode is the built-in compiler's, byte for byte). (S) (waits
  on a copy of nwnsc: none is on the development machine) (from
  builders' reports after 1.14.1)

- **`steps_by_the_engine`'s walker `miss` answered otherwise once**
  (`engine_walk_query.rs`): seen once in 117 runs, cause not shown. On
  2026-11-30, in a whole suite on 3de409fa at a load of about 15, it
  ended at (57.600, 24.900), where the other 116 ended at (57.400,
  26.000) and the test's bound is 26; by its log it went there from its
  first half second and stood there to the end, the other walkers as
  always. Run again with the same test binary: 10 alone, 24 with 48 busy
  loops (load about 60), 80 as 16 servers at once, and the whole engine
  group twice; none failed. Found alike in the failed run: the module
  byte for byte, the compiled script and the walkmesh; its ticks were
  normal. So load and many servers at once did not bring it out, and what
  the server was given did not differ. A walker's failure now prints its
  path with x and y, and the server's log is kept beside the scratch
  folder, its path printed. **At the next failure**, before any run of the
  test empties the folder: copy `engine_walk_query_steps` whole (the
  module, the probe, the `.wok`, `user/`) and the kept log, and note the
  commit, the load and what else ran. No limit or assertion was changed.
  Deferred: waiting on a second failure, as there is nothing left to tell
  its causes apart by.
- **GPU slot inheritance (`mg lock hold gpu`):** half built. A test's
  GPU hold now tells a child it waits on that its slot is held
  (`Hold::tell`: `gpu` in that command's `MOONGLOW_LOCKS_HELD`), and a
  process told `gpu` takes no slot of the machine and one device at a
  time (`slots::take`, `gpu::places`): the slot is the waiting parent's,
  so no descriptor need pass. Still deferred, by the ruling that kept
  it out of this release (Q3): `mg lock hold gpu`, a slot for any
  command, which the paper keeps the how of. It would take one slot,
  export `gpu` and exec the command with the slot's descriptor
  inherited (the variable alone would free the slot when `mg` exec'd
  away). (M, the lock paper, December 2026)

## nasher projects

- **nasher 1.2.2's `-0.0`** (2026-12-06). Moonglow writes a float that
  rounds to zero from below as `0.0`, as nasher does with
  squattingmonk/nasher#134; nasher 1.2.2 writes `-0.0`, and the corpus
  tests read it as `0.0` (`without_negative_zero` in
  `tests/nasher.rs`). Once a nasher release has #134, the normalization
  is dropped; if #134 is refused, Moonglow writes `-0.0` again. (S)
  (waits on nasher's release)

- **`mg merge-gff`: a conversation's lines deleted, moved or renumbered
  on one side** (the [manual](manual/03-modules.md#merging-in-git) has
  the rules). Lines both sides added are both kept, theirs numbered after
  ours (`mg_module::merge`, 2026-11-26), and a conflict writes the
  edits for `mg apply` beside the file. But a side that deleted a line
  (which renumbers every line after it), moved one under another line,
  or has its lines in another order is told apart (fewer lines, a link
  that owned its line gone, a line of the base found at another number
  by `Renumbering::by_lines`) and, with a side that changed lines too,
  is one conflict of all the lines (`/(lines)`), one side's whole.
  Matching lines by what they are (text, speaker, the lines above;
  a line both sides changed is what `by_lines` can't find) would merge
  those as well. Aurora numbers a conversation's lines anew whenever it
  saves one, so a conversation edited in Aurora on both sides is that
  conflict whenever both change lines; and so is the everyday second
  merge: once a branch has merged the other's lines (numbered after its
  own) and both go on adding lines, the next merge's base has the other
  branch's numbers, and its lines are at other numbers on this one (a
  rebase of two commits that add lines onto a branch that did meets it
  at the second). What the guard can't tell from an
  edit: the last line of a list deleted and another added under the same
  line at the same place, taken for that line changed (nothing in the
  file says otherwise), and coincidences like it. (M) (beyond what was
  asked: the work of 2026-11-26 was the lines both sides added and the
  conflict file; deletion was kept filed) (The Domains of Dread's builder
  proposal, C9)
- **Opening a hak from its source, as the module is opened from its
  project** (GitHub issue 60, 2026-12-03). The hak editor opens the
  packed `.hak`, and a linked hak's Save updates its source after it
  writes the hak ([A hak's source](manual/03-modules.md#a-haks-source)).
  Opening the hak from the source folder would pack it at every save,
  which is slow for a hak of gigabytes, and Test Module reads the packed
  hak. (M) (beyond what was asked: the owner's ruling "hak source: as
  recommended" left it out)
- **Saving a linked hak on Windows** (GitHub issue 60, 2026-12-03). The
  save reads what it changed from the old hak first, then writes the new
  hak beside it and moves it over the old one while the editor still
  holds the old one open (as every hak save has done since the editor
  wrote haks as a job). On Linux the move works with the file open. On
  Windows, replacing a file that is open needs a check that it works,
  and that the source update then runs. (S) (waits on a Windows machine)

## Test loop

- **`mg serve` on Windows:** not tried there: the server's console on
  pipes, the links for haks, and Ctrl+C (the server in a console
  process group of its own, `CREATE_NEW_PROCESS_GROUP`, told to `exit`
  by `mg`). (S) (waits on a Windows machine)
- **Test Module and Steam:** a test of a Steam copy follows Read Steam
  Workshop content (5.1.0, the owner's ruling of 2026-11-22, after a
  builder's test looked other than the views): on, the game is told
  which Steam game it is (`SteamAppId`), so that it reaches a running
  Steam and loads the Workshop's content, as when started from Steam;
  off, it is started bare, as Aurora starts it, without the Workshop
  items (`SteamAppId` taken away). Not tried, as the client is only
  ever run here with Steam hidden: whether a bare start on Windows or
  macOS still reaches a running Steam (the install's `steam_appid.txt`
  is in its root, the client started in `bin/<platform>`), and that
  the start through Steam loads every item the view reads. (needs a
  builder's word) (from builders' reports after 1.14.1 and 5.0.0)
- **`mg serve`'s run folders under a shared, guessable parent:** `mg
  serve` and `mg test` make a module's user directory under
  `/tmp/moonglow-serve/<stem>-<hash>` (`apps/mg/src/serve.rs`,
  `run_dir`), the class of what the review's last pass moved out of the
  system's temporary folder (its item 24). Not changed: outside that
  item's list, and the names are stable on purpose so that a module's
  run reuses its folder; whether to move them is the owner's call. (S)
  (what the fixers of the review of November 2026 saw on the way)

## Persistent-world scale

- **Other machines:** budgets were measured on the development machine
  alone: a Ryzen 9 9950X with a Radeon RX 9070 XT and, since the
  [performance audit](performance-audit.md) of 2026-11-01, its CPU's
  integrated Radeon (2 compute units, weaker than most laptops') as the
  stand-in for weaker hardware. Not measured: an Intel integrated GPU,
  Direct3D 12's heaps on Windows, macOS. Not seen either: the game
  client's black of a custom shader's normal map without tangents on
  Windows and macOS (the stock include normalizing a zero tangent; read
  on Linux, `reading_tangents`; Moonglow draws the same black on CI's
  Direct3D 12 and Metal). (S, waits on a builder's machine)

## Frames (a steady 144 a second)

The budget and the measurements are in
[the frames note](research/notes_frames.md). Done: an area's picture kept
between its animations' steps, its drawing at a fifth of the cost (lights
by the ground they reach, materials worked out once, a draw's values by
its number, what is out of sight left out, tiles of one model posed
once, meshes of one model drawn as instances of one draw), the
galleries' pictures made for 2 ms a frame and kept while in sight.

- **A drag on Area Properties › Grass grows the grass again** in 13.3
  to 13.9 ms a frame (`frame_perf`'s `grass_frames_at_144`, "grown
  again (a drag's frame)"), two frames of 144; the backlog gave 0.7 ms
  when the test was added (2026-10-20), and the grass has been reworked
  since. The cause was not looked for. The test names the figure as
  known over the budget and fails past 16 ms (`GRASS_GROWN`), so it
  grows no more unseen. Deferred because finding the cause and bringing
  it under the frame's 6.94 ms goes beyond what was asked (the owner's
  ruling on review 5.16's question 15: file it and give it a budget).
  (M, the review of 5.16.0)
- **Phase 1 of the renderer plan: seven items dropped, one held** (the
  owner's word, 2026-11-30). Nine changes were built on the branch
  `render-p1`, which is kept whole; one, the bones a skinned draw
  writes, is taken here: the frame's time fell, and High's GPU time rose
  beside it, in both timings, its cause unknown; the owner took it with
  that cost after the figure missed its limit by one step of the median
  (one scene, one machine). The rest were timed in pairs on one scene, a
  game client's frame (`frame_perf`'s `client_frames_at_144`), and none
  showed a gain, or a loss, by the rule used, whose floor could miss a
  small step of the GPU's time. Each may come back as an item of its
  own, with a scene that reaches what it changes and the rule it is
  judged by fixed first:
  - the lights chosen anew only by the meshes a changed light reaches
    (fewer meshes choose; the frame's time was not shown to change);
  - the lights' shadow maps kept by caster and light, and maps no square
    reads left undrawn;
  - the game's bind groups and the sort's room kept between frames;
  - renames numbered by their address and kept;
  - particles kept for 10 seconds by an emitter that leaves the nearest
    ranks;
  - a mesh's replaced vertices bound once for a run of draws, and their
    see-through draws bounded;
  - an area's scene settled by counts as objects come and go;
  - held, not dropped: the framebuffer's copy filling the depth alone
    where no program reads the color. Its scene, the water, was not
    timed (next).

  Deferred because their gain was not shown, and the owner dropped them
  as they were. (M each) (Phase 1, November 2026)
- **`game_shaders_frames_at_144` on the water area stops at 288 frames**
  (`FRAME_AREA=water`, `FRAME_COUNT=288`): the check that a dragged
  selection's camera rests fails, before any figure is printed, with and
  without the held item above alike; at 12 frames it passed. Cause
  unknown, not chased: the timing's rule, fixed beforehand, knew only
  the frame budget's exit and did not foresee it. Waiting: the cause, and
  then the held item's timing. (S, Phase 1, November 2026)
- **The largest areas in full view:** Tyrants of the Moonsea's area084
  (676 tiles, 16,000 meshes) with the wheel zooming over all of it: 7.5
  to 9.6 ms a frame since 2 November (9.1 to 10.8 before;
  `frame_perf`'s `sound_ranges_frames_at_144`, named in its
  `KNOWN_OVER`; since 21 November, when M5's V3 opened the area with
  its camera over its ground, about 34 m up, also the wheel of the nine
  views after "close", which zooms out over all of it from where that
  view left the camera: 8.6 to 10.3 ms, and its "all selected,
  walkmesh" view, the whole area drawn from 120 m while turning: 11.4
  to 13.0 ms, of which the overlays are about 2, both named there too),
  its draws
  encoded in 6.1 ms (7.4); TDoD's synthetic
  woods (33,000 meshes in sight, 25,000 draws of meshes mostly drawn
  once each) 14 to 31 ms, as before (its overview with 4x MSAA and the
  Shaders on lands in one of two GPU levels from run to run, the code
  unchanged: the median pinned near 11.2 ms and the quickest tenth 6.8
  to 8.0, or a median of 6 to 8.5 and a tenth of 5.3 to 6.9; the slow
  level is the card's automatic clocks settling near 800 MHz, against
  1,300, because the test waited for the GPU after each frame and
  encoded the next with it idle: alone on the GPU, 18 runs so paced
  were slow, and paced as the app paces its frames, one drawn while the
  next is encoded, 11 of 12 were quick; with another program drawing
  beside it most were quick either way, which is why the same binary
  fell in either. `area_parts` and `render_views` now pace their
  frames as the app does (`FRAME_BLOCKING=1`: as before), and every
  view's figures say the GPU's clock (`mg_testkit::clocks`; "n/a"
  without amdgpu's `pp_dpm_sclk`): compare runs drawn at the same
  clock, two builds still best on alternate frames; [the frames
  note](research/notes_frames.md), 26 November). Done that day: the lights' sets
  numbered as a mesh's lights are chosen and a mesh's choice found by
  its place among the scene's meshes, the sun's shadows planned and the
  game's solid draws sorted on threads beside the other work (the
  pictures the same to the bit). What is left is a draw's and a
  material's own cost, the most of it wgpu's: of area084's encoding,
  wgpu's `finish` a quarter (most of it the see-through draws' 1,270
  changes of material and 2,600 of the meshes' chunk among 9,500 draws, a
  group's textures tracked and their initialized state checked each
  time), the game's draws' values (23,000 blocks, 2.7 MB a frame, each
  written and then copied) a fifth, the batcher a tenth. Tried and
  given up: one indirect draw for draws in a row of one state (wgpu's
  validation of each sub-draw costs what it saves: the woods were a
  millisecond slower), each pass's batcher on a thread of its own (no
  gain), the meshes' chunk in the batcher's state (a third fewer draws,
  no quicker, the GPU slower). Tried on 28 November and dropped:
  the game's solid draws recorded in four render bundles on threads
  (the pictures the same; area084 with the Shaders on 0.3 to 0.5 ms
  slower in three alternated pairs, the woods inside the spread: wgpu
  30 still checks and replays each bundle's commands on the window's
  thread at `finish`, and each bundle binds its state again). Left of
  the draws' values written on threads into the GPU's staging memory:
  wgpu 30's staging view can be sent to another thread, but `push`
  decides each draw's places, templates and shared lights' places in
  turn, so filling them on threads needs it split into placing and
  filling, for about 1 ms at most (`push` is 1.4 to 1.5 ms of the
  woods' 18.7 and area084's 8.7 ms with the Shaders on). Done that day:
  the values written into staging memory in two writes a frame, not one
  for each region and frame block (47 in area084, 82 in the woods),
  their upload 0.05 to 0.12 ms quicker in area084 and 0.11 to 0.16 in
  the woods (alternate frames); an area's meshes lie together in
  the meshes' chunks (`Gpu::meshes_together`, a chunk of about the
  area's size: area092's 9.3 MiB of meshes in 10.1 MiB of chunks
  against 15.4, eight area tabs 61.9 against 77.0), which an area opened
  first had spread over the device's small first chunks: area084 drawn
  by `render_area`, its scene the process's first, encodes in 8.09 to
  8.23 ms with the Shaders on (8.74 to 8.95 before, three alternated
  pairs) and 6.60 to 6.73 off (6.81 to 6.94), and its own view's wheel
  over the overview 7.17 to 7.56 ms a frame (7.88 to 8.12; three
  alternated pairs, Sound Ranges off); and 2,000 of The Domains
  of Dread's placeables tinted in 50 colorways (the review's R22, folded
  in here) now encode 0.16 to 0.25 ms more than untinted (0.63 to 0.95
  in the same runs before), their draws binding another chunk 111 times
  a frame (1,933): what is left is about what their 288 more draws take.
  ([the frames note](research/notes_frames.md), 27 and 30 October, 2 and
  28 November) Kept open (the owner's word, 2026-11-29). (L) (After
  3.0.0, the owner's word, 2026-11-01: 10th by complexity.)

- **CPU time per frame (Moonglow Client's request 11): four ideas not
  worth doing** (the paper "CPU time per frame: Client's request 11, a
  plan", 2 December 2026, reading only; its figures are its estimates,
  not timings). Client's frame takes 0.446 ms of CPU in the inn and
  0.820 ms in the marsh, 6.4% and 11.8% of the 6.94 ms budget at 144 a
  second; nothing here is near the budget. Deferred as not worth the
  work (over-implementing for the gain):
  - **A kept thread pool for the sun's shadow plan:** a parked worker
    cannot borrow `&Scene` without `'static` data, unsafe code or a new
    dependency, and it would save about 10 to 20 µs a frame, only with
    shadows on.
  - **No threads at all:** it gives up the overlap the comment in
    `draw_scene` credits with a twentieth of a large area's frame; fine
    at Client's sizes, wrong for the toolset's large areas.
  - **Merging the area view's submissions:** Client's own step from three
    submissions to two took 0.008 ms in the inn and 0.009 ms in the
    marsh; the next would take about 0.01 ms (1 to 3%), and the area view
    shows `Targets` as an egui image, egui-wgpu owning that submission.
  - **Caching particle batches:** the particles move each frame and
    their quads face the camera, so `sim.update` and `sim.batches` cannot
    be kept; only the scans around them (perhaps 0.02 to 0.04 ms of the
    marsh's 0.123 ms for particles) could, and those need a finer profile
    first.

  The paper's item 1 (no thread for the plan at a shadow opacity of 0)
  is corrected and dropped: it gains Client nothing, as their rig's
  path gives no shadows at all (`View::shadows_of` is `None` with the
  environment's and the creatures' shadows off, and never gives an
  opacity of 0), so the plan's thread was never spawned there. The 4
  to 6% their profile shows in `thread::scope` is the mesh loop
  running inside the scope's closure, or the sort thread (2,048 solid
  draws or more), which a count of the marsh's draws settles.

## Palettes

- **A custom palette's names in the game, issue 13's other half** (a
  builder's "HipÃ³lito" in the DM's Creator, after a save in Moonglow, is
  fixed and seen right in the DM client: the deferred sprint's log,
  2026-10-29). With Polish the editing language, String Edit read and wrote a string's
  English text as Windows-1252 (mojibake, and Polish letters typed
  could not be saved, under an error that named the String Ref). It
  reads and writes the Windows-1252 languages' text as Windows-1250
  then, as the lists did already and as a Polish game shows it, and
  says which letters a text cannot hold (`text.rs`'s `entry_codepage`).
  Left, waiting on the reporter: String Edit on their module with Polish
  the editing language, its names seen right and one saved. (S)
  (from builders' reports after 1.19.1)

- **The palette's Delete says nothing of what names the blueprint.**
  The module tree's Delete reads what names what it deletes
  (`references.rs`'s `named_ui` over `Named`: encounters, stores,
  scripts, strings in scripts that spell its name) and says it, or
  "Nothing else in the module names them."; the palette's Delete,
  with instances or without, never asks, so it neither warns nor says
  that line. Doing it means running the same `Named` read in the
  palette's Delete window. Deferred as going beyond what was asked
  (the request was the placed instances). (S) (Interface's second look
  at the palette's Delete with instances, 2026-12-02)

- **A category emptied after a save keeps an empty `LIST` in the custom
  palette.** Delete Category with blueprints, a save, Undo and a save
  again give the same entries in the same categories, but the category
  that held them for a while is written with an empty `LIST`, where the
  first save wrote none (`palette.rs`'s `updated` drops only the lists
  that the palette or the file as last saved never had). The game reads
  both the same. Undo before a save leaves the file byte for byte as it
  was. Deferred as going beyond what was asked: it is the save's
  general rule for a category that loses its entries, not Delete
  Category's, and changing it changes what every save writes. (S)
  (RulesOfOverwatch's Delete Category, 2026-12-05) New Palette makes
  the case common: a palette from nothing starts with every blueprint
  of the type in its one category, and the builder then moves them out
  into new, empty categories. Once that category was saved full and is
  emptied, it keeps an empty `LIST`. The owner ruled to keep the
  save's rule as it is (T5-3 B, 2026-12-07).

- **Which file the DM's Creator reads for the custom palette.** The
  owner asked whether the game's DM Creator reads `<type>palcus.itp`
  alone, or the skeleton `<type>pal.itp` too. Only a DM client joined
  to a server shows the Creator, and the sandboxed client joins only
  with a CD key (`MG_CLIENT_CDKEY`), which this machine's runs do not
  have. Waiting on the owner's key: `client_render`'s
  `joined_dm_creator_reads_the_custom_palette` (ignored; a skeleton and
  a custom palette that name category 40 differently, and an item
  category in the custom palette alone) answers it by its pictures.
  Moonglow keeps both files in step either way. (S) (The owner's T5,
  2026-12-07)

## Custom content data (2DAs and talk tables)

- **The empty entries of BR95 are not reproduced in the Sky Box list.**
  With the game's skyboxes.2da, TDoD's (`tdod_top`, padding rows 7 to
  99), and authored tables with `****`, `""`, short and reserved rows,
  the list shows no empty row, and leaves out the rows Aurora leaves out.
  What was fixed are the blank tiles of Select Sky Box (a reserved row;
  TDoD's skies on a device that holds textures of 8,192 pixels). Waiting
  on the builder: which window, which haks, which version. (S) (BR95,
  reported by a builder)

## Area visibility

Nothing open.

## Editing in the area view

- **Q and E turn an unseen start marker, and Adjust Location still
  works on it:** with the marker hidden (Show Start off), the start
  location selected is still turned by Q and E and moved by Adjust
  Location…. It has been so since 5.12. Deferred as going beyond what
  was asked (the Outliner's Start Location row left it as it was); what
  Aurora does with its start marker hidden is unchecked. Size: S.
  (Interface's review of the Outliner's Start Location row, 2026-12-02.)
- **Add Light Here over a lake puts the light under the water:** the
  menu's point is the lake's bed seen through the water, and the light
  goes 1.5 m above it: on Rural's water tile (bed -3.4, surface -1) at
  -1.9, 0.9 m under the surface. A light is a placeable, and a
  placeable placed or pasted there goes on the drawn water. It was so
  before the context menu rework, which changed the menu's Paste alone
  to take the water's point. Deferred as going beyond what was asked
  (what a command does, not its row in the menu). Size: S. (The context
  menu rework of 2026-12-08.)

## Rendering: creatures, particles, water and shaders

- **A door's, placeable's or item's turn cut to a tenth, on Windows
  and macOS** (GitHub issue 65, 2026-12-07). The area view draws the
  turn as the game's server cuts it
  ([findings](findings.md#a-doors-placeables-or-items-turn-is-cut-to-a-tenth-of-a-degree)),
  with the arithmetic measured on Linux, where the server and Moonglow
  both use glibc's `sinf`, `cosf` and `atan2f`. A server on Windows
  or macOS uses that system's C library, and Moonglow there uses its
  own: a turn that lies within a few millionths of a degree of a tenth
  could be cut otherwise. CI shows the two libraries do differ there:
  Moonglow's arithmetic gives 37.9° for a Bearing of 38° on Windows
  (38.0° on Linux) and 6.0° for 6° on macOS (5.9° on Linux), so the
  unit test holds off-glibc turns to within a tenth. Whether the
  game's own server there cuts as Moonglow does is unmeasured.
  `orientation_look` run with that system's
  client (its built-in server) would settle it. (S) (waits on a Windows
  machine and a Mac)

- **Texture replacements on meshes with materials, unmeasured
  edges** (GitHub issue 59, 2026-12-03; waiting on a client run, which
  needs clearance before the client is started). Moonglow now draws the
  issue's seventeen cards as the game does
  ([findings](findings.md#a-texture-replacement-on-a-mesh-with-a-material)),
  but `part_textures_renamed_look` (`client_render`) has no rows for
  them, and these are chosen from the rule, not measured: a replacement
  of a normal, specular, or roughness map name does nothing; a new name
  that is an MTR brings all its slots and parameters, and one with no
  `texture0` (filtered out by `mg_preview::replaced`, which keeps the
  old texture) does not make the mesh lose its `materialname` material;
  every mesh of an object with a replacement loses its `materialname`
  material, not only the mesh that the replacement names; a mesh that
  loses one takes a material named like its bitmap.
- **The frame budget of the game's shaders (M3 of [the shaders
  proposal](shaders-proposal.md)):** what the Shaders switch, on by
  default, leaves over the budget or unchecked. (from M3, 2026-10-21) (An area's first look: since 2026-11-02 the pipelines a module's
  areas drew with are kept for the next session and made as the module
  opens, the owner's choice of the two ways the entry offered; with the
  programs cached, area092's look changed 28 ms after it showed and The
  Domains of Dread's woods' 77 ms, and now neither: drawn by the game's
  programs from the first frame they show (asked for with the module's
  first frame), the area opened as the module opens or a second later. The first session's, and a module never opened before, as
  before.)
  - **A dense area seen whole is still slower with the switch on.**
    TDoD's synthetic woods (24 by 24 `mst04` tiles, 400 placeables,
    33,000 meshes on screen) zoomed out: 15.8 ms a frame on against 13.1
    off (was 34 and 26), turning 28 against 21 (was 51 and 36); the GPU
    3.7 against 3.5 (was 6.1 and 7.3). Both over the budget; the bar (on
    no slower than off) not cleared. The game's draws bind two groups a
    material change and more pipelines (796 changes against 349), write
    their values through each program's plan, and are more draws (a
    swaying program's box grown by a meter joins fewer). `NO_DISCARD` 0
    for every material (notes §M.10) not looked at. ([the frames
    note](research/notes_frames.md), 27 October) The review of November
    2026 measured the woods' draws encoded a fifth to a third slower
    than on 27 October, in steps of 1 and 2 November (its Z2, [the
    finders' page](review-2026-11/mechanical.md)); the figures above are
    27 October's. Profiled on 10 November (shadows off, The Domains of
    Dread's haks as rebuilt on 9 November, three runs, the lowest; the
    GPU's figures with the switch on are those haks', not comparable
    with 27 October's): half
    the draws seen whole bound another of the meshes' 13 chunks than the
    draw before (12,621 of 24,965), and Moonglow's own see-through draws
    now go in runs of one chunk too (2,159 changes); the game's keep
    their runs by material, whose pipelines cost more to set again.
    Draws encoded, seen whole: 12.6 ms with the switch off (14.8 before,
    10.2 for the build of 27 October with the same haks), 16.1 on (16.4,
    13.4); turned 17.9 off (19.7, 15.6), 27.4 on (27.7, 22.3). The whole
    frame with the wheel turning: 14.3 ms seen whole and 22.2 turned off,
    16.9 and 29.9 on. What is left against 27 October (2.4 ms seen whole
    off, 2.7 on, 5 turned on) is no one thing in the profile (taken
    before the change): wgpu's
    encoding of the pass (29% of the frame's samples), placing the draws
    in batches (16% with its look for draws met), writing the frame's
    values (12%), sorting (9%), the reach of the lights (8%); the game's
    see-through draws still change chunk at 13,900 draws seen whole.
    Taken apart again on 25 November ([the frames
    note](research/notes_frames.md), 25 November): the game's draws set
    group 1 and the zero vertex buffer again at every draw (5,514 binds
    each seen whole); now each is set only where another is bound, about
    11,000 commands and 1.0 ms of encoding less, measured as both paths
    on alternate frames of one `render_area` run; `frame_perf` at load 2
    to 9 cannot tell 1 ms apart (draws encoded seen whole, on, 16.95
    before and 16.1 after; turned 28.1 and 29.1; the window's frame with
    the wheel turning seen whole, on, 17.5 before and 19.5 after, not
    confirmed either way). Draws encoded seen whole 16.1 ms on against
    12.8 off, turned 29.1 against 19.2 (the lowest of three). What is left is the game's programs
    themselves: 5,500 to 7,500 pipeline changes against 3,200 off, two
    groups set at each (the vertex program reads `texUnit0`, so group 2
    is the material's), and the game's see-through runs by material
    changing chunk 21,800 times against 5,900. Tried and dropped: the
    chunk in their state (slower), a run split by chunk (inside the
    spread). Left, as a change to how every mesh is stored for less
    than the gap: the meshes' indices in one buffer for every chunk, so
    that a chunk change binds a vertex buffer alone (5,300 fewer chunk
    changes were worth 0.4 to 0.5 ms; halving the cost of 21,800 would
    be about 1 ms at most, against 3.3 seen whole). Done on 28 November:
    the meshes' indices lie in chunks of their own, an area's in one or
    a few, so a chunk change binds its vertices alone; the indices bound
    again at each chunk change, on alternate frames of one `render_area`
    run, were 0.0 to 0.25 ms of the woods' encoding seen whole and 0.08
    to 0.35 turned, less than that estimate (the cost is the vertices'
    binds and the draws; `render_area`'s woods now bind 12,779 index
    chunks against 17,449 vertex chunks a frame). The draws' values are
    uploaded in two writes a frame, not 82: 0.11 to 0.16 ms less, on
    alternate frames. `frame_perf` in six alternated pairs (load 5
    to 22), with the meshes put together too: the draws encoded seen
    whole, on, lower in five pairs of six (the median difference 2.6
    ms), turned, on, in all six (0.9 to 7.3, the median 2.7); spread too
    wide at that load for a figure (the calmest pair: 16.63 to 15.91
    seen whole, 25.05 to 23.85 turned; off 12.91 to 12.95). The pipeline
    changes (5,673 turned against 3,167 off) are the see-through draws',
    back to front: fewer would change their order, and so the pictures.
    `NO_DISCARD` 1 is the client's for 1,043 of the 16,823 meshes seen
    whole (frame_perf prints it): putting more of them on a program
    without the cut would draw differently where a texture's alpha is
    under the cut. What is left of the gap: 2.9 ms seen whole (15.9
    against 12.95, the calmest pair) and 6.5 turned (23.85 against 17.3).
    Kept open (the owner's word, 2026-11-29). (M)
- **See-through meshes** are drawn in two parts: what is nearly opaque
  of them (alpha from 0.95) with the depth written, then the rest over
  everything solid, back to front, writing none. (A builder's report:
  blue-white patches round plants and along shores at a slant, in a
  base-game tileset: a plant's soft edge drawn before the ground behind
  it kept the ground from showing, and the water under it showed. Shown
  in a renderer test; the reporter's area, which isn't here, and a real
  Mac were dropped from what waits, the owner's word, 2026-11-29;
  compared with the client on a rural shore, ttr01's tile 7 and its
  water (`reading_shore`, 2026-10-29): no patches in either, the water
  as the client's with the Shaders switch on.) A mesh of mesh `alpha`
  under 1 (of an instance drawn whole, not a cut-out) is drawn in one
  part since 2026-11-02, blended and writing its depth, in its model's
  order, as the client draws them (`reading_see_through_crossing`: a
  card listed after another and behind it is hidden where they overlap;
  a ribbon behind one is hidden too); its texture's soft edges blended
  as they are, writing their depth as the client's do. Two models' such
  meshes are put in order by their instances' origins (where each stands
  from the eye, not its meshes), the meshes of one in its order, as the
  client orders two dynamic placeables'
  (`batch8d_see_through_two_models`, 2026-11-25; the origins against the
  meshes in `batch9_see_through_statics`, 2026-11-26). An uncompressed
  texture's smaller levels are plain means since 2026-11-26, its
  transparent texels' colors counted, as the client makes them
  (`batch9_soft_edge_levels`; [the findings](findings.md), "The client
  makes an uncompressed texture's levels by plain means"); a compressed
  DDS's own levels are used as stored. Static placeables' such meshes
  are drawn as the client's since 2026-11-26, and tiles' since
  2026-11-28 (`batch9_static_tile_alpha_mean`, 21 pairs predicted, all
  held): by their textures' alpha means, the highest first, before the
  dynamic ones', whichever is nearer (read from the client's code with
  the owner's leave, after three batches had found no rule; the
  placeables' runs of it (`batch9_static_alpha_mean`) are READ in the
  findings, no table kept, no picture or log left; [the
  findings](findings.md), "Static placeables' see-through meshes go by
  their textures' alpha means"). Since 2026-11-28 every kind of
  see-through mesh is in that list, as the client's
  (`batch10_soft_kinds_in_a_model`, `batch10_static_against_soft` and
  `batch10_see_through_confirmed`; [the findings](findings.md),
  "See-through meshes of every kind go in one list"; made from 72 pairs,
  computed 24 + 24 + 24; of 13 predicted from it 11 were right and it
  was changed for the two others, so the final rule has had no fresh
  test until 2026-12-01's, the findings; only test cards of ours were read): a soft texture's soft part
  and a mesh of `alpha` under 1 alike, static ones by their means (a
  bitmap naming an MTR by the mean of its own name's image, 1 without
  one), then the dynamic objects by their
  origins, an object's meshes in its model's order with those of
  `transparencyhint` after the others, more than 16 of those in
  libstdc++'s `std::sort` order (textures of one mean among the static
  ones: "Settled"). Grass is put among the dynamic objects by its own
  depth, after the static meshes: how the client orders grass against
  them was not read. Each see-through mesh of alpha 1 costs two draws.
  On macOS the solid part's discarded fragments wrote their depth (the
  plant's edge hid the ground again) until the shader stopped at each
  discard: seen and mended on the CI's Mac, a virtual one. (S)
- **A static MTR mesh's mean, the cases no run covers** (`see_through_fresh`
  and `see_through_mtr`, 2026-12-01; [the findings](findings.md),
  "See-through meshes of every kind go in one list"): the mesh goes by the
  mean of the image of its bitmap's own name, as the client's. Not seen in
  the client: a TXI's `alphamean`, an own image of TGA, PLT or DXT1,
  shiny water (`iwd01_water01`, of its own kind), a renamed bitmap,
  `materialname` and a dynamic holder.
  Waiting on a client run. (S)
- **A dynamic see-through mesh and static water, unsettled**
  (`see_through_fresh`, test 11): neither rule came out by the test's own
  measure, which the area's fog breaks in Moonglow's picture too
  (`see_through_fresh_fog`). A run of the same scene with the fog off would
  read it by the measure; it waits on a word. (S)
- **Static water and a static card** (`batch10_static_against_soft`,
  pair 17, Shaders off): the red card behind the water is not seen through
  it, where the client shows it: Moonglow's own water is opaque, whatever
  the order (drawn before it or after, the pixels are the same). To be
  fixed by the owner's word (2026-11-30), separately: still open. The test
  holds the pair by name and fails when it reads as the client's, which
  it can't while the water is neither green nor see-through (the patched
  `fswater` is the Shaders on's). Pair 16, the card before the water, is
  fixed (2026-11-30): water with the hint goes after the see-through
  meshes ([the findings](findings.md), "See-through meshes of every kind
  go in one list"). The client's picture is `client.png` of the reading
  `batch10_static_s` (retail, not in the repository; its sha256
  7f42c56163b92d8ac80aacd433c969c3eea318a0c38998b0d20bfaaa3b669f1d).
  No game picture holds water of mesh `alpha` under 1: a client
  run's card for it would be a soft card behind and before static water
  of mesh `alpha` 0.7 (no design for client runs on see-through meshes is
  in the repository to name it in). (the client pictures' audit,
  2026-11-29) (S)
- **Custom creatures from the Vault and CEP** (a builder's report,
  [issue 3](https://github.com/jadzziaa/moonglow-toolset/issues/3)),
  fixed against the content itself. Two of its four rules are settled in
  the client: a supermodel's animation scaled by `setanimationscale`
  plays at the product of each link's scale but the owner's (since
  2026-11-02; `batch6_supermodel_chain`, [the findings](findings.md),
  "An animation played through a chain of supermodels is scaled by each
  link"), and a bitmap name over 16 characters is cut to 16 for its
  TGA (`placeables_look`: a `bitmap` of 20 characters drawn with the TGA
  of its first 16; [the log](log.md), the entry "Compile Models and
  `mg pack --compile-models` compile a mesh of more than 21,845
  faces..."). A third, the blank lines among ASCII skin weights, is
  settled by the client and read as it reads them
  ([the findings](findings.md#blank-lines-among-a-text-skins-weights)).
  A body part drawn only where the base has its node (`mg_preview`'s
  `Composed`, `hangs`) is the client's too (2026-12-01,
  [the findings](findings.md#custom-creatures-rules-read-in-the-client-2026-12-01)).
  The reporter's "stopped
  animating" (Mindwitness) wasn't seen as such: here it animated, with
  its skin torn by the shifted weights. A mesh with `bitmap NULL` drawn
  in the part's own PLT is the client's (2026-11-10,
  `part_textures_look`, row F). Waiting: the model viewer's own check of
  names over 16 characters (the Moonglow Viewer session's). The Mindwitness's
  pose is dropped (the owner's word, 2026-11-29). (S)

- **With the game's shaders, pictures of some areas differ from renderer to
  renderer:** unexplained when filed; a cause since shown for what was drawn,
  below. Measured on one machine (Radeon RX 9070 XT, RADV, Mesa 26.3.1,
  2026-11-30), Prelude's and Chapter 1's 118 areas, two cameras, day and
  night, fog off and on, 1, 4 and 8 samples, 640 by 400, in the unchanged
  build and also under `RADV_DEBUG=nohiz`: one scene drawn by four renderers
  of one process gives pictures that differ between them in 22 areas of that
  run (`estate`, `hodge_estate`, `map_m1q4a`, `b`, `c`, `e`, `g`, `h`, `i`,
  `j`, `l` and `o`, `mapm1q2h2`, `prisonfourthflr`, `prisonmainfloor`,
  `prisonsecondflr`, `prisonthirdfloor`, `thepeninsula`, `thoms`,
  `townhouse1`, `warehouse`, `zoo`), more at 4 and 8 samples than at 1; other
  areas (`map_m1q4d`, `f`, `m` and `n`, `siril`) did between processes in a
  first run and not in this one, so an area can vary unseen. It is seen with a
  sky and without one. Between two processes of the unchanged build, 308 of
  5,448 settings differ, by at most 37 pixels and a step of 42. One scene and
  several renderers are enough to see it; whether building the scene adds to
  it is not measured. With Shaders off and `nohiz` none of 11,769 differed.
  After the sky's fix (the [log](log.md), 2026-11-30), in the normal mode, the
  pictures that are off the one of `nohiz` in settings where that is one
  picture are 54 and 8 of the two draws of each setting (241 to 271 before);
  those outside the 22 areas, 12 and 0, are in `map_m1q4m` and `map_m1q4f`.
  **After the order of draws** (the [log](log.md), 2026-11-30): the game's
  solid draws were sorted by pipeline ids and materials' places, which differ
  from renderer to renderer, so of two surfaces in one place the winner did.
  Sorted by content, six renderers of each of three processes draw one picture
  in all 1,848 settings of 40 areas under `nohiz` (the old order: 430 differ,
  in 27 areas). What stays: the 39 pictures after an area of many lights ("The
  lights' shadow maps stay small", in this list); the 78 other areas,
  Moonglow's other draws and the normal mode without `nohiz` were not drawn
  anew. Open for those. Deferred because the fix it was seen beside is another
  fault, and finding its cause is work of its own. (M, the sky's fix, November
  2026)
- **The lights' shadow maps stay small after an area of many:** their atlas
  (`LightMaps::hold`, shadow.rs) is made larger where a frame needs more maps
  and never smaller, whatever is drawn after; past 64 maps its tiles are 256
  texels, not 512. So a renderer that drew an area of many maps (`m0q1b`, 106)
  draws a small area's light shadows coarser than a fresh one does. Measured
  on one machine (Radeon RX 9070 XT, RADV, 2026-11-30, `RADV_DEBUG=nohiz`, the
  game's shaders, 40 areas of Prelude and Chapter 1, 1,848 settings): 39
  pictures of `prisonmainfloor`, `prisonsecondflr` and `prisonthirdfloor`
  differ between a renderer that drew the Prelude first and one made new at
  Chapter 1, by 4 to 79 pixels and a step of 7 at most; with the atlas laid
  out for exactly the maps asked (a scratch program) none does. Changing the
  atlas between frames that differ in their maps (day and night) would make
  it, and draw every tile, again, so a fix needs slack, and it changes
  pictures. *Design, not built* (S, about 30 lines in `hold` and a test): the
  layout grows at once as now, and shrinks to `atlas_layout` of the most maps
  asked in the last 120 frames of that renderer, where that is a smaller one
  for all of them. A view that goes between day and night within that time
  keeps the larger. It costs one new atlas and every tile drawn again in the
  frame it shrinks, and for those 120 frames the pictures are the coarser ones
  still (a screenshot taken at once differs from a fresh renderer's, as now);
  a frame's picture drawn after it must be asked for, or a still view keeps
  the coarse one. Less memory is held after: 2,048 texels square for 4,096.
  Deferred because it goes beyond what was asked (the order of draws) and
  changes pictures, which is the owner's to decide. (S, the draw order,
  November 2026; meant for 5.11.0)

- **The client tests' reference camera is fitted with too wide a view.**
  `client_render.rs`'s `FIT_*` are `Camera::GAME_FOV` (48 degrees) and
  `GAME_ENTRY` (19 m, 50 degrees from straight down, 1.25 m up), and
  `TURNED_*` is `GAME_SCRIPTED_12_45` (11 m, 44 degrees). A script's camera is
  drawn at 45 degrees ([findings](findings.md#the-skyboxs-height-and-a-scripts-camera));
  the entry view of 2026-11-30's client run agrees with 20 m and 45 degrees,
  pitch and focus as they are (18 places within 0.8 px, mean 0.2; the fitted
  camera: mean 6.4, at most 11.6 px, at 1024 x 768). The error is near 0 at
  the middle and grows to the edges and the far rows. Moonglow's picture and
  the judge take the same camera, so they can't show it. Seen before and put
  down to the fitted camera: `batch8d_soft_foot_depths` (the client's
  particle 23.10 m from the eye, Moonglow's 22.10), `batch9_soft_edge_levels`
  (a shift measured by hand).
  - What rests on it, by reading the uses (5 places read again by a second
    reader; the tests' other parts not read whole): 138 tests in 28 files of
    `client_render`, all run by hand. 18 files name the fitted field of view,
    distance or pitch themselves (`sky_fog.rs`, the nineteenth that names a
    `FIT_*`, takes the focus height alone and 45 degrees); 10 reach it through
    a helper. 48 tests in 16 files judge by position (points projected,
    places chosen by it, or fitted), 25 of them with an assert on it, 90
    compare a picture (about 76 only print a difference). 31 assert. 108
    take the fitted distance or pitch, 30 the field of view alone with a
    distance and pitch of their own (`close_camera`: 0.92 of the script's
    distance). Cameras of their own at 48, in `heads.rs`, `upright.rs`,
    `batch8d.rs` (`batch8d_phenotype_15_parts`), `batch10.rs`
    (`batch10_held_skin`) and `part_textures.rs`, are beside this.
  - What each needs: the constants fitted again at 45 (the entry view 20 m,
    50 degrees; `SetCameraFacing(f, 12, 45)` as asked), then every test above
    run on pictures kept before (`MG_CLIENT_PICTURES`, `MG_CLIENT_CAPTURED`),
    redrawn and judged anew, no client, against what it said before; a test
    whose verdict or figure changes is told by itself (a bound made for the
    old camera isn't moved to fit). Some 22 need the client
    (`animated_objects.rs` 10, `transition_outlines.rs` 10 (the pointer's
    places), `batch7_fountain_phase`, and some of `batch4.rs`'s shots), and
    `moonglow_light_shadows` needs none. Of the kept folders, which are
    still there was not looked at.
  - Size: the constants a line each; the judging anew is a piece for itself
    (28 files; days of looking, estimated). A test or two at a time is possible,
    the judge and Moonglow's picture of a test changing together.
  - Until then a client design compares its camera with
    [findings](findings.md#the-skyboxs-height-and-a-scripts-camera) before it
    is hashed, and shows its judge failing on a picture taken by another
    camera.

  Deferred as going beyond what was asked (a custom creature's card test,
  whose run the camera made void; no card was read from it). (November 2026)

- **The player's race sets the height its camera looks at.** Moonglow's views
  and the client tests take 1.25 m over the feet (`Camera::GAME_FOCUS`), the
  first pregenerated character's, an elf's; a human's is about 0.25 higher, a
  dwarf's 0.25 lower ([findings](findings.md#the-skyboxs-height-and-a-scripts-camera)).
  Deferred as going beyond what was asked: no view of Moonglow's has a player,
  and it stands with the fitted camera's own entry above. (December 2026)

- **The scene is resolved twice in a frame that copies the framebuffer.** The
  pass is ended, the copy made and the pass begun again, and both ends pass
  the resolve target (`renderer.rs`'s `scene_pass`, `copy_framebuffer`). Read
  in the code; nothing seen reads the resolved picture between. To be checked
  first (every user of the target), then timed. Deferred as going beyond what
  was asked (the cost of Moonglow's own shiny water). The work on that water
  stopped: see "Moonglow's own water, made cheaper: stopped" below. (December 2026)

- **A stock tile's buckets at night: which alpha a keyed mesh takes.**
  - The day is settled. The client keeps Moonglow's order (A1): each tile model's
    meshes of one texture take its first mesh's alpha. Design 5's run read it on
    2026-12-02 ([findings](findings.md#stock-tiles-buckets-in-an-area-by-day)), and
    that half of the question is closed.
  - The night is open. When a tile's night animation keys a mesh's alpha, the mesh
    might keep its bucket (B1, Moonglow's), take its own animated alpha (B0), or
    take the file's alpha (B2; B3 is the animation not played). This is not read.
  - The run had one spot, the only place the occlusion search allowed: the player
    at (13, 12), `tcm02_c04_21` at tile 0, `tcm02_f07_04` at 6. Its telling tiles
    kept only 507 and 520 px at the least, against the 400 a pair is decided on.
  - At that spot the run failed its doctored control. In B2's doctored picture,
    `c04_21`'s B1/B2 pair had 51 of 507 px unlike the winner (10.06 %). In B1's,
    the third tile had 465 of 4,493 px unlike B1 (10.35 %). The judge allows 10 %,
    and that limit stays as chosen.
  - Waiting on a design of its own for the night. (M, the tile run, December 2026)

- **Moonglow's own water, made cheaper: stopped.**
  - The work was in two steps: first WGSL override constants `CLEAR` and `LINEAR`,
    then a Clear for each effect.
  - The owner stopped it after two timings came out void by the clock rule.
  - The branch own-water-merge (9bc588ce) and the figures are kept outside the
    repository.
  - Stopped by the owner, 2026-12-02. (December 2026)

- **The client's own dangly step rate under a steady 60:** whether its
  springs step once a frame isn't known. The client's pictures changed
  about 15 times a second under the limiter at 30, and about 31 at 60,
  inferred from its clock's steps there of 65, 97, 162 and 227 ms (2, 3,
  5 and 7 times 32.4); the runs' own frame counts are unread. A factor of
  about two hangs on it: the speed of `mg_render::dangly` is near what
  the strips give under the limiter at 60 (how it was chosen isn't
  recorded), and if the springs stepped
  at about 31 a second there, a client at a steady 60 would swing up to
  1.95 times as fast (inferred). (S, waits on a client run) (from
  [the dangly rule](animated-objects-proposal.md#moonglows-rule-mg_renderdangly))
- **Whether dangly meshes under-swing where a vertex meets its limit
  isn't settled:** one west picture decides it (four east ones don't).
  `limits30`, constraint 127: 0.208 m past the anchor seen west in one
  picture (the same picture as 128's reading), 0.157 east in four;
  Moonglow draws 0.174 averaged over phase at 60 updates a second. 192:
  0.129 west, 0.106 east, 0.123 (recomputed by the pipeline). A run of
  the limits with the limiter at 60 would be needed, and none has been
  run. (S, waits on a client run) (from
  [the dangly rule](animated-objects-proposal.md#moonglows-rule-mg_renderdangly))
- **With the game's shaders, an area read again is drawn brighter than
  when it was first opened:** a 4 by 4 area on a hak's cobbled tileset
  measured a mean of (64, 59, 59) as first drawn and (83, 76, 73) after
  the haks were closed and opened again (Moonglow's own shaders: the
  same both times), with or without the views held while a command runs
  (`view_picture.rs`' `a_command_s_closed_haks_leave_the_view_as_it_was`,
  which allows for it). Which of the two the client matches is not
  known. Found while testing the area-view picture; outside that
  request, so deferred as beyond what was asked. (M, needs a client
  comparison)

## Models and textures

- **The lava's DDS alone, with its rippling TXI, is left out by the
  client; Moonglow draws it gray.** In `procedure_dds_beside_tga`
  (`client_render/batch6.rs`) the client draws no card of the game's
  `tde01_lava01.dds` with its TXI and no TGA, where
  `batch6_procedure_on_dds` drew the zombie's coals and the floor stones
  under the same procedure flat gray, as Moonglow draws all three. What
  tells the two apart (the TXI's `channelscale`, `channeltranslate`,
  `defaultwidth`, or `alphamean`, or the picture) is not known. No builder
  content is known to hit it: the game's and the Abyss tileset's lava
  have a TGA, which both now draw. Deferred because it goes beyond
  BR87's fix and needs a client reading of its own: cards that change one
  of those lines at a time. (S, builder report BR87, December 2026)

- **A skin's vertex that no bone weighs, in a face.** Moonglow draws the face
  without the vertex's weight (a custom creature's rule). A card of it was
  drawn in the client on 2026-12-01 and not judged: by calculation its
  triangle is 302 px there, outside the limits set before (180 to 300), and
  no limit was made anew. The reading stands unproved and unrefuted. Waiting
  on a client run: limits for that camera, fixed before any picture, or a
  card with more room between the three readings. (December 2026)

- **A material's parameters without a render hint:** Moonglow keeps an
  MTR's parameters (Specularity, Roughness, Metallicness and the rest)
  when it clears the maps of a mesh with no render hint: `Renderer::slots`
  in `mg-render`'s `renderer.rs` reads them at lines 2621 to 2627 at this
  tip and clears the map names after, about lines 2676 to 2682. Whether
  the client's `fslit` takes them is not compared. Waiting on a client
  run: cards of ours with a material of parameters alone and no hint,
  beside Moonglow's, need the game client. (S)

- **The own image of a texture whose MTR names another image is decoded
  beside it** (`own_image_mean` in `mg-render`'s `renderer.rs`, for the
  mean a static mesh goes by; READ, not measured): load, not frame;
  measured when something says it costs. (S, December 2026)

## The main window and its panes

- **The light theme's own colors:** it is the redesign's Light theme
  (`mg-uikit`'s tokens, since its M2; this entry said egui's); the script
  editor's syntax colors and the conversation editor's line colors
  follow it, the Faction Editor's sliders keep Aurora's red and blue
  (legible on both: `conversation_and_factions_in_both_themes`, which
  shows Basic's chart), and so do its matrix cells' frames and the
  Reactions panel's bars (legible on both: `screens.rs`'s
  `board_factions` in the light theme, Advanced with Reactions beside
  it, shows the red and blue cells and a friendly bar), and the area
  view's overlays are drawn over the 3D view, whatever the theme. Every
  window picture of `screens.rs` was looked through in it on 26 November
  (1,266 pictures, 495 distinct, about 384 looked at): the conversation
  tree's words, garbled after a theme switch, were the one fault, fixed;
  disabled text (2.9:1, as designed), warning text and empty fields
  measured within the tokens' rules; a selected gallery card's thin rim
  on a dark card is left to the owner, who ruled on the gallery's rims.
  What else a builder who uses it finds wanting waits on that builder.
  (S) (a senior builder's review, October 2026)
- **The Menu key and Shift+F10 for every context menu:** the row-copy
  lists, the inventories, the equipment slots, the text menus, the
  read-only GFF rows, and the Problems headings open their menu from
  the keyboard, and the module tree, the palette, the Resources list,
  the hak editor, the galleries, a table's column heading, Open Script,
  and a conversation's line do not. One rule for all is
  a change to each list's focus and keys. (M, beyond what was asked:
  the context menu rework of 2026-12-08 reworked the menus' rows,
  [the model](context-menus-proposal.md#7-deferred))
- **Copy All Names in the menu of a model's textures:** the Appearance
  panel's texture menu has Copy Name and Copy All Names, and the menu
  of a model's or a tile's textures has Copy Name alone. (S, beyond
  what was asked: a new row; the context menu rework of 2026-12-08)
- **Open in Moonglow Viewer on a placed object's row of the module
  tree:** the area view's menu of the same object has it, and the
  tree's row and the Outliner's have not. (S, beyond what was asked: a
  new row; the context menu rework of 2026-12-08)
- **An editor in a window of the system's own** (GitHub issue 46, open:
  the script editor on a second monitor, beside the toolset). Any editor
  opens as a movable window with Options › General › Open editors › As
  Floating Windows, but those windows stay inside Moonglow's. Real
  separate windows were answered on 2026-11-25 as a larger piece of
  work, the issue staying open for it. (L, beyond what was asked so far:
  the owner's word starts it) (GitHub issue 46)
- **The menus by the keyboard** (GitHub issue 9), on egui's own menus:
  Alt alone or F10 opens the first menu and closes them (over an area's
  view F10 is Select Tiles', as in Aurora), Left and Right
  go between menus (round the ends), Up and Down between rows (past
  separators and rows that can't be chosen), Enter and Space choose,
  Right and Left open and close a submenu, and the pointer over another
  menu's name opens it while one is open. The marked row is drawn as
  selected. Alt and a menu's first letter (underlined) opens it (unless
  a command was given that key in Options › Keyboard; not AltGr), a
  letter with a menu open goes to the next row that begins with it, and
  Escape closes the submenu the keys are in before the menus; all of it
  under test (`menus_by_the_keyboard`, Alt alone by its modifier
  events). Waits: Alt alone on Windows, where the system may take Alt
  for its own menu (a Windows build). (S) (from builders' reports
  after 1.19.1)
- **A long dropdown that grew to the window's edge, not seen growing
  here:** the open list of a dropdown with a Filter field (Area
  Properties › Audio › Ambient Sound, Day) widened over 5 to 10 seconds
  under Windows. On Linux it grew once, by its scroll bar's width, on the
  frame after the one that measures it, and never again (100% to 175%
  interface sizes, frames of 1/144 s, the window at fractional
  positions, the pointer moving and the wheel turning over it); its
  width is now set when it opens, the same every frame, which closes
  the way any growth took. To check under Windows at the builder's
  interface size. The other dropdowns (no Filter field, no list of
  their own inside) keep egui's sizing, which can grow by the scroll
  bar's width once. (S) (Troubletcat's report, October 2026)

- **The forms' Interface nits left after 5.13.0** (Interface's review of
  the forms work, 2026-12-02; deferred for time: the owner's release that
  night, by the orchestrator's word):
  - `mg_uikit::scrolling::keep_wheel` ignores a disabled `Ui` and a
    scroll area whose `scroll_source` leaves the mouse wheel off. Latent:
    no such list today.
  - A store's and a placeable's Inventory side by side have no inner
    scroll of the column itself: in a view about 330 tall or less, the
    wrapped tabs, the header and the list's 120 floor exceed the column's
    200 floor, and the list's foot is cut. Not seen at 1000×600.
  - The nested-scroll sweep (`form_pages.rs`,
    `every_scroll_inside_a_form_s_pages_keeps_the_wheel`) pairs a
    `ScrollArea::` with the next show call by text, and leaves out the
    wizards, `tile_select.rs` and `script_wizard.rs`.
  - Before the forms work: the creature's equipment label "Selected
    Item: none (click an item; Ctrl+click…)" (`creature_lists.rs`) has a
    semicolon and a title-case "Item" in a label, against the style
    guide.
  - Space on a list's cursor row scrolled out of view does nothing: the
    creature's lists act on it only inside the range `show_rows` draws
    (`creature_lists.rs`, the classes, skills, special abilities and
    spells lists; Feats is fine).
  - Space on several of a store's rows makes one Undo step a row
    (`store.rs`, the Infinite toggle); Delete is rightly one.
  - The Tab wrap (`widgets.rs`, the dialog on top) is untested in two
    cases: with nothing focused in the main window and a tool window
    open, Tab goes into the tool window; and a focusable widget made
    after the top dialog in the same frame can take the forward wrap.
    The item's icon grid (`item.rs`) has no Tab stop where the icon
    chosen is not among the base item's numbers and cell 0 is out of
    view.
- **Aurora raises a creature's hit points to one a level as its
  Creature Properties open** (a wizard 30 with 20 base hit points shows
  30 on Statistics, and its challenge rating counts 30). Moonglow keeps
  the stored hit points and rates them as Build does, so such a creature
  can rate one lower in Moonglow's Creature Properties than in Aurora's.
  Deferred for its unintended consequences: a form that changes the file
  as it opens marks the blueprint changed and rewrites a field the
  builder did not touch. Doing it waits on the owner's word.
  ([the note](research/notes_creature_cr.md#what-creature-properties-shows),
  the epic undead report, 2026-12-04)

## Remappable keys

- **Shift+Insert in the window itself:** it asks the backend for the
  clipboard (`RequestPaste`), and the paste comes a frame later; the UI
  tests stand in for the backend, and the keys were not pressed in the
  running program on Linux, Windows or macOS. Shift+Delete in the module
  tree no longer deletes the resource (it is a cut, which the tree does
  not take). (S) (Sacha's report on 2.5.4) (waits on the keys pressed
  in the running program: the owner's on Linux, Sacha's on his system)

- **A default key for View › Wrap Lines:** it has none. Alt+Z (a
  common one elsewhere) is free in Moonglow and in Aurora, but on macOS
  Option+Z types a character (Ω) into the script while the text has the
  keys; a builder can give the command any key in Options › Keyboard.
  (S) (BR98, a builder's request) (waits on the owner's ruling: no key,
  Alt+Z everywhere but macOS, or another key)

## NUI Creator (the review of its pull request, October 2026)

The NUI Creator came as a contributor's pull request and was brought in
line with the codebase before it was merged: its frames (26 to 35 ms after
an edit, now 1.4 to 2.4), one Undo step a field, the toolset's labels,
headings, name window and OK and Cancel, typed errors and lossless
settings in `mg-nui`, Build through the module's compile path, its tests
where the crates keep theirs, and a client test of what its checks say of
the game. This is what that review left, and after it what the
contribution itself states as not done or not checked.

- **Left by The Domains of Dread's NUI Creator asks (October 2026)**
  (AccessKit; the asks are the module project's
  probe, `tdod-modulework/docs/systems/nui-creator-probe.md`; done on
  2026-10-29: a state for one row, variants of several groups, binds held
  to their properties' rules, a list's rows out of view and the title in
  `layout`, the layout's schema, the Creator's Import…, the hand-run
  `a_module_s_windows_are_laid_out_as_json` gone; moved: "`mg` links
  `mg-ui`" to "`mg` builds the GPU stack by default", "the preview is not
  the game" and `layout`'s `overlaps` to "Where the preview is known to
  differ from the game"):
  - *AccessKit on newer Linux desktops, not yet read there*: eframe
    0.37 (2026-11-26) brings `accesskit_winit` 0.34 and `accesskit_unix`
    0.24.1, which watches the session bus's `org.a11y.Status.IsEnabled`
    (at-spi2-core 2.62's), so the tree is offered where 0.36's waited
    for `ScreenReaderEnabled` forever. Every input of the suite is named
    (`mg_uikit::FieldLabels`, kittest 0.37's check over the UI tests).
    What is left: a desktop agent's or Orca's reading of the running
    window on the owner's desktop, which a session here doesn't start
    (Moonglow is never run on the desktop by it). (S, waits on the
    owner's run on the desktop)
  - *AccessKit was checked on Linux only*: the GUI checks for Windows
    (`x86_64-pc-windows-gnu`) and eframe's AccessKit for macOS
    (`aarch64-apple-darwin`); CI builds them, and no one has read the
    tree with a screen reader on any of the three, nor in the Flatpak
    (`--talk-name=org.a11y.Bus`, from reading `accesskit_unix`). Its
    cost with an assistive program connected, `FRAME_ACCESSKIT=1` in
    `frame_perf` on the campaign's 117 views: 0.86 ms a frame on
    average without the tree, 0.97 with it, the most 0.55 ms more (a
    long script, 0.73 to 1.28); none over the budget. Without one,
    nothing. (S, waits on a screen reader's user)
- **A scroll bar's end button held, the owner's call:** the client
  scrolls a bar every frame its end button is held, by 1% of the bar's
  length in whole pixels (`reading_scrollbar_end_buttons`), and the
  preview's list, group and text bars now do too (the review's N9).
  Three choices of the client reading's to confirm:
  - the rate is the client's at 60 frames a second: the client's speed
    follows its frame rate, so no one value matches every player;
  - some presses on the client's text control moved nothing, for a
    reason not settled, so the text scrolls at the rate of a group of
    its height;
  - the list scrolls by pixels at the same rate, where the client moves
    one in whole rows: snapping to rows was left out.
  (S) (the review of November 2026, N9)

## Automation

- **Plugins, beyond API 0.4** (`plugin-proposal.md`; commands and checks
  in sandboxed Luau are built; 0.2 added a file or folder the user
  chooses, haks written with their leave, areas and terrain, pictures;
  0.3 files written into a chosen folder, 2DAs and talk tables as
  values, and events, whose own gaps are below, under "Plugins writing
  into a folder"; 0.4 what is selected and
  open, commands in right-click menus, fixes for findings, a plugin's
  own tests, settings, a project's own plugins, a resource's own events
  and the after-create hook; 0.5 (3.3.0) a batch of strokes, more kinds
  of setting, more of what a command is for and the menus it is in, a
  fix that asks, archives of several plugins and the rest of this
  round's gaps; 0.6 (2026-11-02) exporters, importers, wizards and
  panels, the proposal's "API 0.6"):
  - **A builder's terrain tool (NWN Mapper) as the measure:** it sculpts
    a free height field, paints texture layers and a walkmesh, bakes
    placeables and a lightmap in, and writes a tileset's group (a model
    and walkmesh per tile, textures, materials, a patched `.set`). A
    plugin can now take such an export into a hak and make the area
    (`examples/tileset-import`, tried on the builder's earlier export:
    149 files, an area of one of its groups drawn from the hak). What
    the tool itself does is out of a plugin's reach: there is no view
    to draw in or brush to take input from, and baking textures in
    Luau would be slow. Sculpted terrain inside Moonglow would be a
    feature of its own. (L) (After 3.0.0, the owner's word, 2026-10-30:
    9th of 9 by complexity.) Designed on 2026-11-02, the owner's word
    being design first, then build: [the terrain
    proposal](terrain-proposal.md) (a mode of the area view, a tileset
    of the area's own, layers blended in the game by a shader Moonglow
    writes, six milestones, the readings to take in the engine and
    client, eleven questions), its recommendations accepted by the owner
    the same day, the terrain shader to be offered under MIT. Nothing is
    built: waits on the owner's word to start M1, and on dafena's answer
    (a license and an export, which the owner asks for).
  - **Not tried in the application on a desktop:** the folder and the
    hak question were driven through the UI harness and `mg`, not with
    the real file dialogs (the file dialog of `open_file` filters by
    the extensions asked for; that filter was not seen on a desktop
    either); nor were a project's plugins' question (and Allow All, the
    folder looked at while open), the settings' form (the kinds of 0.5,
    Choose… for a folder, Tidy Up; rendered as `plugin-settings` and
    `plugin-settings-kinds`), the menus of 0.5 (tiles, categories,
    groups, tabs, the script editor, Find References, Advanced Search),
    Verify's fixes (a fix that asks, Fix All, Undo) and the events of
    3.3.0 (Save As, the makers, Manage Plugins' time), and what API 0.6
    added (File › Export's and Import's submenus, the save dialog's
    filter of an exporter's kind of file, a wizard's pages, a panel
    docked beside the area; rendered as `plugin-export-menu`,
    `plugin-wizard-check`, `plugin-wizard-page`, `plugin-panel`): all
    driven through the UI harness. Waits on a desktop session. (S)
  - **No list to install or update from:** plugins come as files; the
    proposal has an index with API 1.0. Remove is for what Install from
    File installed; a folder copied in by hand is deleted by hand. (M)
  - **The 2DA editor's faults with fixes:** the 2DA editor is another
    package's this round; its faults offer no fix yet. Waits on that
    work. (S)
  - **The type file was not tried in an editor:** it loads as Luau, and
    tests hold it to have every name and the reference's parameters
    (`the_type_file_has_the_whole_api`, `the_reference_says_what_the_code_has`),
    but it was not checked with the Luau language server: neither
    `luau-lsp` nor `luau-analyze` is on the development machine, and the
    Luau that mlua builds in has no type checker (no `Analysis`). Waits on
    a download of `luau-lsp` (or `luau-analyze`), the owner's to allow.
    (S)
  - **External programs** as plugins (a protocol over standard input and
    output, for Python or Nim): designed (the
    [proposal](plugin-proposal.md#external-programs-the-design-2026-11-01):
    JSON-RPC over standard input and output, the reference's names as
    its methods, marked as running with the user's rights), not built:
    left for its own round, after this one's S items, in the owner's
    order of the brief ("last, if room remains"). (M)
  - **The window with plugins was run on Linux only:** the application
    itself was driven on an off-screen display there (plugins installed
    from archives listed and enabled, a command as a background job, a
    form answered, Undo, a check in Verify Module, the enabled plugins
    kept over a restart, `--no-plugins`), and the rest through the UI
    harness. On Windows and macOS the tests pass in CI, but nobody has
    used plugins in the window there; and the file dialog of Install
    from File was not driven anywhere (the harness answers for it). (S)
  - **A table's description's `faults` looks no strings up**
    (`mg.twoda.describe`): a `strref` column's string is not held to a
    talk table, which would come from the plugin host. The last of the
    2DA editor's entry (the rest done in the deferred sprint,
    2026-11-02); left because `crates/mg-plugin` was another package's
    that round, not begun. (S)
  - **A finding that covers a missing hak's errors** (`covers = { hak =
    "name" }`, The Domains of Dread's request for API 0.13): Verify was
    to count the missing-resource errors that a missing hak causes under
    the plugin's finding, in place of a line for each. Moonglow cannot
    tell which missing resources a missing hak would have held: the hak
    is on disk nowhere, so its contents are unknown (`verify::Missing`
    has no hak; NWSync's origins name the haks of a manifest, which are
    then not missing; the doctor's cache keeps what was found in haks
    that are there). Counting every missing resource under the finding
    would hide a real broken reference (a misspelled resref) behind the
    missing hak. Deferred for that consequence. It could be done where
    something says what the hak holds: a listing of its resources kept
    beside the project (its build's manifest, say), which the builder
    team would provide. (M, API 0.13's brief, 2026-12-03)
- **What a plugin's job makes the host hold, the owner's call:** 512 MB
  (`HELD_LIMIT`), beside Luau's 256 MB, since one picture of the 64
  million pixels a plugin may decode is 256 MB by itself; tables and
  pictures give their bytes back when the plugin lets go of them, so
  there is no line limit on `tlk:set` and no count limit on fixes (the
  review's C2). Whether 512 MB is the bound wanted is asked. (S) (the
  review of November 2026, C2)
- **A byte order mark on a conversation's CSV, the owner's call:** Import
  Lines reads a CSV that begins with one (the review's V5); should the
  CSV export begin with one, so that Excel reads its accents (other
  readers then see the mark)? Asked. (S) (the review of November 2026,
  V5)
- **A cap of a layer's meshes** (plugin API 0.12): what the caps count
  (entries, models, triangles) is not what costs. RUN, 2026-11-30 (one
  machine, 3440 by 1400, a view turned each frame): 250 tiles add 1.32
  ms of the CPU's frame with 82,250 triangles, 116 dragons 2.77 ms with
  249,748: 5 to 6 microseconds a tile, 24 to 27 a dragon; the GPU passed
  every step (+1.45 ms at 1,997,984 triangles). INFERRED from the code:
  the cost is of each mesh, and more of a skinned one, which is not
  instanced. At the caps area026 and area092 keep the 144 frames a second
  (INFERRED sums: at most 4.5 and 5.6 ms of 6.94); the densest area with
  the Shaders on is at or over it, turning over at 7.5 ms and up (6.2 to
  6.7 without a layer). A cap in meshes needs a run of its own for its
  number, and cheaper meshes the renderer's draw list: beyond what was
  asked. (M)
- **A layer's instances kept between frames** (plugin API 0.12): made
  anew each frame drawn (READ): `Drawn::placed`, then
  `AreaScene::placed_models`, which copies the node matrices for every
  entry of a model with an idle. INFERRED, not profiled: 0.5 to 1.5 of a
  tile's 5.3 to 6.4 microseconds, 1 to 2 of a dragon's 24 to 27; keeping
  them would gain 10 to 25 % for the tile and under 10 % for the dragon,
  no step of the caps. They change with the lists and Show, the load
  order, the area's model, an object as dragged and whether creatures
  cast shadows; not with the time, the selection or the lights. Beyond
  what was asked. (S)
- **Twine and the `moonglow` object:** a conversation through Twine
  keeps its end scripts, delays and zoom in a `moonglow` object of the
  story's `StoryData` (the review's V7); whether Twine itself keeps that
  object when it saves the story is not checked. Where a story says
  nothing, `mg dialog-import` keeps the replaced conversation's
  settings. (S, waits on Twine) (the review of November 2026, V7)

## Tileset authoring

- **A tileset with holes** (a builder's report: a big old tileset,
  merged by hand, drew no tiles at all) is read tile by tile, as the
  game reads it: a tile without its section or a model draws nothing,
  the area's problems and Verify (`set-hole`) name the holes, the line
  ends and lengths the server refuses are errors and a mix it reads a
  warning (`set-line-ends`, the rule read in the engine 2026-10-30), the
  tileset editor shows the holes, and a model that is there and can't
  be read is said to be, with why, not "not found". Not done:
  - The builder's own tileset (trf01, 2813 tiles) has no holes and CRLF
    line ends, and Moonglow draws its tiles whose models the game has:
    why it draws none of theirs is not known without their hak (its
    models, or the module and the haks it lists). The log now says,
    for each model left out, whether it was found and why it can't be
    read. (S, waits on the builder's hak)

## The install, starting and crashes

- **The recovery copy written at a panic** holds the work as the frame
  that panicked left it (a change applied in it is in the copy); one in
  a thread of its own has the next frame write it, and one in eframe's
  own code has the application write it as the unwinding drops it
  (2026-10-29, `recovery.rs`'s tests). Not tried in a real crash: on
  macOS a panic unwinding into the system's code aborts (after a
  frame's copy is written; one in eframe's code there may abort before
  the application is dropped), and eframe's unwinding through the event
  loop was read in its code (`run_app_on_demand` on the stack), not
  crashed on Linux, Windows or macOS. (S) (waits on a crash on Windows
  and macOS) (Sacha's report, 2026-10-25)
- **The fixes of the review of November 2026 on Windows and macOS,
  compiled, not run there:**
  - Windows: the recovery copy's lock (`File::try_lock` on
    `<stem>.lock`, a second window's copy `-2`: C27's second half), its
    Windows branch compiled for `x86_64-pc-windows-gnu`, not run; a lost
    device (R8), tested here by closing a device, not by a real driver
    reset; an archive's hak named with a colon or a control character
    left out (P21), the names taken on Linux, the write on Windows not
    tried.
  - macOS: the system's version read from `SystemVersion.plist` for a
    graphics record (R25), from reading, its pure parts unit-tested;
    Option with a key that types kept for a text field (S16), from
    reading; Test Module's look for a running game asking `ps` within a
    time limit (the editors' smaller notes), unchecked there.
  (S, waits on CI's runs and on a Windows machine and a Mac) (the
  review of November 2026)

- **Steam Workshop content** is read (Options › General): each item's
  `override` folder as a layer under the user's own, its `portraits`,
  `ambient` and `music` under the user's and over the game's, its `hak`
  and `tlk` folders searched. Which of two items' wins in the game isn't
  known (the lower number here), and where the game puts them against
  the user's own folders is from how it is described, not measured: the
  client runs here with Steam hidden, never started, so it waits on a
  builder's reading with Steam. (S) (from builders' reports after 1.14.1)
- **Finding the game:** Steam's libraries are read from its
  `libraryfolders.vdf` (a game on a second drive), GOG's usual folders
  tried, Steam's own folder read from Windows' registry (`reg query`
  of `SteamPath` and `InstallPath`: held by Wine's `reg` in
  `steam_folder_from_this_machine_s_registry`), and Beamdog's client's
  libraries from its `settings.json` (as neverwinter.nim's
  `findNwnRoot` reads them; else `~/Beamdog Library`), 2026-10-29. Not
  tried where they live: a real Windows with Steam elsewhere (a folder
  of other than ASCII letters, which `reg` prints in the console's
  codepage), Beamdog's client on any system, and the reporter's case (a
  second drive on Linux), covered by the list. Since the review of
  November 2026 (F20) the usual folders are tried before any drive
  letter, so that a GOG or Beamdog install is found before one in an
  unlisted `X:\Steam` or `X:\SteamLibrary`: not timed (that needs
  Windows with an unreachable mapped drive), and its `reg.exe` path not
  run. (S) (waits on a Windows
  machine and a Beamdog install) (from builders' reports after 1.14.1)
- **The graphics backend** (Options › General, `mg_render::backend`;
  El Grillo's report, October 2026: an AMD Radeon PRO's tiles gone one
  by one through AMD's Windows Vulkan driver, 25.10.37.03, drawn right
  with `WGPU_BACKEND=dx12`; Heed's, since 2.11.0: a Radeon RX 580 on
  Windows 10 drawing nothing of an area through Direct3D 12, right
  through Vulkan). Automatic keeps Direct3D 12 first for AMD on Windows;
  the startup check (`mg_render::probe`) takes the other backend where
  it draws nothing, the lit check (`probe::probe_lit`, once the game's
  data is read) checks a lit, textured mesh by Moonglow's own shader and
  by the game's, and the area view's watch (`mg_render::watch`) offers
  Restart with … where drawing collapses later. Neither case was
  reproduced: each is imitated (`guard::blank_draws`, `fail_on`,
  `fail_program`, `stall_textures`). Left over:
  - Heed's machine: 2.13.0 drew nothing there through Direct3D 12 on
    Automatic and neither check said so (2026-10-28). What could get
    past them was closed after 2.13.0 (frames that never get ready are
    judged after 20 s with nothing finished; tiles whose models failed
    are expected; a look the GPU doesn't give back is given up; the
    pipelines' internal errors are caught, FXC's failures on
    `fslit_nm` and `fslit_sm_nm` among them; the lit check; the watch
    writes what it sees to the debug log), and Direct3D 12 compiles with
    the DXC shipped beside the programs since (`mg_render::dx12`;
    FXC, where `dxcompiler.dll` is missing, can't compile those two nor
    Heed's `fhss_skintile`, a copy of `fslit_nm`). The startup check passed there and draws unlit meshes alone,
    so Moonglow's own unlit pipelines draw on that driver; why the rest
    doesn't is not known. Waiting on Heed, with the next release: the session's
    debug log (`%APPDATA%\Moonglow\logs`: its `graphics` and
    `graphics watch` lines, and any `[WARN` or `[ERROR` ones; the
    `graphics:` line now ends with the compiler taken, which should be
    DXC), any
    `crash-*.txt` or `model-failure-*.txt` in `%APPDATA%\Moonglow` from
    2.13.0 and the next (2.13.0 wrote one where FXC failed a program, as a
    crash though it went on), whether a notice appeared, whether the
    area is drawn with the Shaders button off on Direct3D 12, and whether
    the skin tile is drawn by the game's shaders now (DXC compiling for a
    real driver is checked on CI's software one alone, WARP). (S, needs
    the builder)
  - El Grillo's machine: 2.13.0 renders well on his Radeon PRO
    (2026-10-28), on Automatic's Direct3D 12: that confirms Direct3D 12
    there, not the watch on his Vulkan case. Waiting on him: Vulkan
    chosen in Options, whether the watch's notice appears as the tiles
    go. The owner decides Automatic's order after both. (S, needs the
    builder)
  - Why AMD's Vulkan driver loses the tiles isn't known: Moonglow's use
    of Vulkan may be at fault (a validation run on that driver would
    say), nor why Heed's Direct3D 12 draws nothing, and nothing was
    reported to AMD. Until then every AMD GPU on Windows takes Direct3D 12
    first (the renderer's tests run there on CI, through Microsoft's
    Basic Render Driver, and Metal on Apple's Paravirtual device: the
    2.13.0 run drew the shared buffers at a base vertex, textures read
    on threads, the game's programs written for the tests and the
    framebuffer's copies). (M, needs the hardware)
  - The window's adapter is chosen by Moonglow (egui-wgpu's adapter
    selector), which leaves wgpu's power preference and surface check
    to it: `pick_adapter` repeats wgpu 30's order of adapter kinds and
    the app checks the surface. A later wgpu that orders otherwise is
    not followed by itself: look at it at the next wgpu bump. (S)
  - **OpenGL is not offered, and is tried on one machine.** The
    renderer draws on wgpu's OpenGL back end (`WGPU_BACKEND=gl`): its
    93 picture tests pass on Mesa radeonsi, and the three causes of the
    failures are guarded without OpenGL. What stays open: NVIDIA and
    Intel drivers, Windows and GLES are untried (waiting on machines to
    try them on); whether Options offers OpenGL among the backends in
    the adapter pick, and the wording of the fallback message where it
    is taken (the owner's decision); and anti-aliasing on OpenGL, which
    draws one sample a pixel until wgpu-hal makes multisampled textures
    there (waiting on wgpu). (S each)
  - `mg` and the other headless renderers take Automatic (or
    `WGPU_BACKEND`), not the GUI's setting; Moonglow Viewer, which builds
    on mg-render, doesn't use `pick_adapter` yet. (S each)
- **The texture and picture readers end detached, holding the GPU:**
  the threads "moonglow textures" (`mg_render::renderer`) and "moonglow
  pictures" (`model_view`) hold `Gpu` clones and end by themselves, so
  one still working as the process exits can race its end, as the
  shader worker and the lit check did (a crash at exit, debug builds
  with Vulkan's validation layer only, which release builds do not
  load; none with the layers off). Those two are joined at drop since
  M5's S1; these are not: they are replaced mid-session (the texture
  reader whenever the game data changes), where a join would hold the
  window. Not seen to crash (picture readers 0 in 10 lone runs).
  Likewise since 28 November "moonglow let go" (`jobs::let_go`), the
  one thread pictures' models are dropped on (before, a thread started
  for each frame's), idle but while it drops them.
  Deferred for the unintended consequence, by the owner's ruling of
  2026-11-22. (S, the owner's ruling; M5 S1's review)

## Documentation

What the [audit](docs-audit.md) of 2026-10-12 could not put right with a
few proven words needs a decision or a rewrite and is listed there, per
document; the entries here that name the audit are that list in short.

- **The wiki corrections were never submitted** (`wiki-proposal.md`);
  all fifteen pages are unchanged upstream (the mirror's sync of
  2026-10-26). Each page's edit is ready to paste in
  [wiki-corrections/](wiki-corrections/index.md) (the passage, its
  replacement, an edit summary, the evidence); submitting them waits on
  the owner. (S) (the documentation audit of 2026-10-12)

- **The manual contradicts itself in these places.** The house-style
  rewrite of 2026-12-03 kept each statement as the original wrote it.
  Each waits on a ruling of which statement is true, as reconciling them
  is beyond a rewrite that may not change a fact. (M) (the manual's
  house-style rewrite, 2026-12-03)
  - [Modules](manual/03-modules.md): a hak's changes apply when the
    module opens again, and elsewhere at once.
  - [Blueprints](manual/05-blueprints.md) and
    [Differences](manual/12-differences.md) say different things about
    what **Static** does to a placeable's transform.
  - [Blueprints](manual/05-blueprints.md): where the **Pop Out** button is.
  - [Plugins](manual/15-plugins.md) and the plugin chapters: the API
    version is given as 0.9, 0.11, and 0.12.
  - [Plugins](manual/15-plugins.md): Settings says `mg` reads and keeps
    the user's settings, and the command-line section says it keeps none.
  - [Writing plugins](manual/16-writing-plugins.md): the test keys for
    haks and written files against the closing paragraph; with
    [Plugin API reference](manual/17-plugin-api.md), whether the hak is
    the only file written.
  - [Areas](manual/04-areas.md): what Ctrl+wheel does with nothing
    selected, and "past those three" after five flags.
  - [The main window](manual/02-main-window.md): when the Outliner shows
    (beside an area only, against other editors in the F6 row and
    **Folding it**), "a hak" in **Folding it** but not in the F6 row, the
    script's Bottom Dock panels listed three ways, and **Appearance
    Gallery** with and without its ellipsis.
  - [Build and test](manual/09-build-and-test.md): a placed object's
    problems are errors, against rows that give it a warning
    (`appearance-range` is an error for blueprints too); the
    repository's `latest` file against the cache's `latest/` folder;
    the module always saved before a test, against **Test From Here**
    without saving.
  - [Options](manual/10-options.md): the intro names Sounds, Verify,
    Keyboard, and Updates as pages without headings, and Test Module and
    Language have none either. Shadows gives "about 160 MB at
    3440×1440", which nothing in the code or the docs supports (the
    renderer review gives 100 to 150 MB at 3440×1400). The
    `WGPU_BACKEND` list leaves out `gl`, which the code accepts.
- **Headings and descriptions keep their contractions.** "And what it
  doesn't" (`README.md`), "What the API doesn't have" (the plugin API
  reference), and the frontmatter descriptions of Coming from Aurora and
  the plugin API reference. Links and the app's code depend on the
  anchors, so changing them goes beyond the rewrite. (S) (the manual's
  house-style rewrite, 2026-12-03)

## The code itself (the code review of October 2026)

A review of the whole workspace for dead code, clumsy code and code
written twice found more than it changed. What it changed (some forty
commits, with a test for all but one of the bugs it fixed) is in the
history; what it left is done, the last of it (typing in a very large
script) after 3.0.0, on 2026-11-02 (the [log](log.md)).

- **Recordings don't note the talk tables:** `GameData::record` notes
  what is read from the resources (`ResMan::record`), not `string()`'s
  lines. GameData holds its talk tables without their files (the
  callers read and set them), so noting them would take every loader
  passing the file along. Moonglow Viewer's pictures read no strings:
  its crates call `table()` alone. Deferred as beyond what was asked.
  (S, the read recorder, December 2026)
- **Recordings don't note a container read directly:** code that reads
  a layer's `container` itself (mg-module's Verify, palettes, baking
  and search, a few mg-ui views) goes around `ResMan::record`. None is
  on a picture's way: mg-render's gray-texture check reads a copy
  `texture_layer` has noted. Deferred as beyond what was asked (each is
  a change to a reader no recording needs). (S, the read recorder,
  December 2026)

## Written more than once (the review of 2026-10-21)

Five reviewers read the workspace for logic written more than once, a
builder having said that AI-written code "reimplements a lot of stuff in
minorly different ways instead of building one source of truth". Where
copies had drifted into a wrong result, the fix went through one place
with a test (the log, 2026-10-21). This is what is left: places by file
and line as they were that day, found by reading, not by running unless
it says so. One question settles most of them: which copy is the source
of truth, and does each caller's difference matter.

## Claims, protected areas and the project's commands (the builders' proposal, C6 to C8)

The Domains of Dread's builder proposal (its section 3, and the hand-back
proposal's section 8.2 to 8.4): the claims table, claimed areas read-only
or asked about before a save, Claim This Area and Release Claim, merged
areas' Tag and ResRef asked about before they change, `mg claims`, and
File › Project. What is left:

- **The project's commands on Windows** (`cmd /S /C "<text>"`, the
  command's text as written, no console window, since the review of
  November 2026's D16, as for `mg nwsync`'s upload) are tested by CI's
  runs of the UI tests, and D16's Windows-only unit test
  (`a_quoted_program_with_a_quoted_argument_runs_as_typed`) was
  compiled here for `x86_64-pc-windows-gnu`, not run: CI runs it. Not
  on a builder's machine with a real update script. (S, needs Windows)
- **`view_picture` on Windows:** `MOONGLOW_VIEW_PNG` unset with no
  picture, tested by `if defined` in `cmd`
  (`the_view_picture_is_named_or_unset`, and the UI tests' `windows`
  scripts in `view_picture.rs`), was run on Linux only; CI's Windows run
  takes the same tests. Not run with a builder's PowerShell submit. (S,
  needs Windows)

## Release and packaging

- **Open in Moonglow Viewer from the Toolset's Flatpak** (deferred:
  real unintended consequences). The Toolset's Flatpak cannot start a
  program outside its sandbox, and its sandbox does not see the PATH or
  `~/.local/bin` of the host. Thus Moonglow finds no Viewer there, and
  the item is not on the menus (an Options path inside the sandbox
  still works). To start the Viewer from there, Moonglow would run
  `flatpak-spawn --host`, and the manifest would need
  `--talk-name=org.freedesktop.Flatpak`, which lets the Toolset run any
  program on the host: a change of the sandbox for the owner to rule
  on. Size S. The owner's ruling T6 (Toolset 5.21).
- **Open in Moonglow Viewer, run only here: Windows and macOS**
  (waiting on a machine). The search order of each platform is unit
  tested on Linux (`open_in_viewer.rs`), and the stand-in tests run on
  Unix. Starting the real Viewer from the installer's folder on Windows
  and from `Moonglow Viewer.app` on macOS is not checked. Size S. The
  owner's ruling T6 (Toolset 5.21).

- **Run only here: the macOS app, and an update installed from the app
  on macOS** (GitHub issue 28's install, built 2026-11-02:
  [the design](update-install-proposal.md)):
  - The app and disk image are built by CI and run by a builder on
    macOS since 3.15 (a report of 2026-11-08: resizing the Open dialog
    aborted Moonglow). That crash is winit's (rust-windowing/winit#3992:
    a native file dialog runs its own loop inside the frame, and an
    event it brought made winit panic where nothing can unwind); winit
    0.30.13 is vendored with the event kept for after the frame instead
    (`vendor/winit/MOONGLOW.md`), checked here by compiling it for macOS
    and by CI's macOS build, not by running it: it waits on the
    reporter's word that a resized dialog no longer crashes. The lasting
    way, should winit not fix it, is file dialogs that don't block the
    frame (asked for and answered a frame later), which touches the 63
    places that ask for a file: beyond what was asked. (S, waits on the
    reporter)
  - Installing an update on a Mac (the disk image's app copied out with
    `hdiutil attach` and `ditto`, swapped in as Moonglow closes, started
    with `open -n`) and on Windows (the installer run silently with
    `/MOONGLOWRESTART=1`, which `moonglow.iss`'s second `[Run]` entry answers;
    the zip's files moved aside and in while `moonglow.exe` runs). Their
    steps are unit tests here (`mg_update::install`), the AppImage's and
    the zip's swap run on scratch copies; none was run on the system it
    is for. Since the review of November 2026 `hdiutil`, `ditto` and
    `reg` run by their full paths with a time limit (F19), and the
    unpacked zip and the copied-out app are checked again before they
    are swapped in (F23): on a Mac, anything that writes into the staged
    app before Moonglow closes (a `.DS_Store`) would refuse the install,
    which needs a Mac to rule out. On Windows the issue's reporter
    (silent-rock, 2026-11-03, closed) says the updates work; which of
    the two ways (the installer or the zip) was not said. (S, needs a
    Mac; the other of the two ways on Windows waits on a machine there)
- **Windows signing:** the installer isn't code-signed, so SmartScreen
  warns. (S, needs a certificate)

## NWSync content read

- **Test Module's user folder on Windows without links:** Test Module
  gives the game a user folder of Moonglow's that links the player's
  (`test_module::content_user_dir`): symbolic links, else junctions for
  folders and hard links, else copies, for files, each file's made again
  at every test. Its tests (`a_content_user_directory`,
  `a_content_user_directory_follows_the_player_s_files`) run on every
  system CI runs; a game started on it on Windows and macOS, with a
  module of NWSync content, waits on a run there. (S, needs a Windows
  machine and a Mac)
- **Haks written from NWSync, end to end:** written and read back from
  made-up storage and manifests in the tests; a whole persistent world's
  (one of 16.6 GB) waits on a machine that has downloaded it all
  (`mg nwsync-haks MODULE --out DIR` says what it wrote and how long it
  took). (S, waits on a machine with the content)
- **`mg serve --real-user-dir` on Windows without symbolic links:** in
  the player's own folder Moonglow places a hak or talk table from
  NWSync as a symbolic link, else a copy; a copy is a file of the
  player's to the next run, which then refuses to replace it (never
  replacing the player's files comes first). Checked on Linux; on
  Windows without the right to make links it waits on a run there.
  (S, needs a Windows machine)
- **Checked against a real game's NWSync storage:** the reader follows
  the client's schema (`fixtures`), and was checked against a made-up
  storage alone; a run of `mg nwsync-status` on a machine whose game
  has joined the server waits on one. (S, waits on a machine with the
  game's storage)

## The code review of December 2026 (5.16.0)

What [the adversarial review of 5.16.0](adversarial-review-5-16.md)
left, none of it in the code:

- **The owner's 18 questions:** answered and done on branch
  `ar516-rulings` (2026-12-05), each said in
  [the report's questions](adversarial-review-5-16.md#questions-for-the-owner).
  What one of them files is under Frames ("A drag on Area Properties ›
  Grass grows the grass again").
- **A test command's leftovers on Windows** (review 5.16's VW2): on
  Linux and macOS the next test stops what a test command left running
  after its shell ended (its process group). On Windows a command has no
  group, and once `cmd` has ended, `taskkill /T` finds nothing under it;
  a job object made for the command would hold its tree. Deferred for a
  real consequence: the job object changes how every project command
  starts on Windows, and none of it can be run or checked on this
  machine. Waiting on a Windows machine. (S to M)
- **Not run:** the full-corpus tests (`MOONGLOW_FULL_CORPUS=1`), which
  the release runs; and nothing on Windows or macOS, where the review's
  one Windows-only change (`mg lock`'s exit status) was cross-compiled
  alone. Waiting on those machines. (S)

## The project's names for fields (GitHub issue 63)

- **What `[fields.<type>]` still cannot name:** the spells of a class
  (lists inside each `ClassList` entry, `KnownList0` to `9` and
  `MemorizedList0` to `9`), the Feats page's and the inventory's
  columns (the Feats page shows one list of names, and the inventory
  shows slots and item rows, not columns of fields), and the columns of
  the Visuals page's texture, animation, and shader tables (lists two
  levels down: `TextureReplace/TextureReplaceLi/...`). Issue 63's nested
  fields named the lists, columns, struct fields, and rows that the
  deferred entry listed (the owner's ruling NF-1: A, NF-2: A); these
  were not among them. Deferred as beyond what was asked; waiting on a
  builder's ask. Size: S to M. (Issue 63, part 1, nested fields.)

## Questions asked, unanswered

Each waits on its reporter: with no word by 2026-11-12 (a month from
the owner's ruling of 2026-10-12) it is dropped, and said so in the
log. None is filed here now; El Grillo's Vulkan question waits, in its
own entry ("The graphics backend").

## Settled: as it is, by decision or by design

Nothing is left to do on these; they are kept so that a report of one
is not taken for a new gap.

- **A row whose STRING_REF no talk table has is left out, not shown as
  `BadStrRef(N)`** (the owner's ruling SB-2 A, 2026-12-09): read on the
  oracle (BR95), Aurora's Sky Box shows such a row (16777216 without a
  module talk table) as `BadStrRef(16777216)`, even with a `****` label;
  Moonglow's row lists (`GameData::named_row`, shared by every one) leave
  it out where its label is `****`, and show the label otherwise.

- **The area view swings no dangly mesh** (the owner's ruling of
  2026-11-29, "no for now"): hair, capes, robes' panels and tails swing
  in the model and blueprint previews alone, the area view drawing
  without `mg_area::Live`. Deferred for that ruling, to be taken up if
  the game is read swinging a garment ([the
  proposal](animated-objects-proposal.md#dangly-meshes-in-composed-2026-11-28)).

- **Alt + drag in Paint, Select Tiles and with a tile brush: moves the
  view, always** (the owner's word, 2026-11-29): there Alt + drag always
  moves the view, whatever is selected (the review's A14; elsewhere,
  with a selection, it raises or lowers it). (the review of November
  2026, A14)

- **A drag when a key changes the mode: dropped** (the owner's word,
  2026-11-29): a drag under way is dropped, not committed, when a key
  changes the mode (the review's A12). (the review of November 2026,
  A12)

- **The review of November 2026's performance fixes without a timing
  view** (settled as they are, the owner's word, 2026-11-29: a
  drag of 5,000 objects and the opening frames and panels still over
  their line by a little): its fixers ran no timing test and named the
  views that would show each change. The reviewer's run of 10 November
  timed every view the timing tests have against the review's figures
  (nothing slower but where the builder's rebuilt haks changed what is
  drawn, and world_perf's content doctor, fixed: V6, V10, V12), and gave
  views to the five largest costs that grew with the module (D20, D23,
  B22, A18, N16; [the log](log.md), 10 November). The renderer's six
  (R9, R12, R13, R15, R16, R22) have theirs since 26 November
  (`frame_perf::render_views::renderer_fixes_at_scale`, [the
  log](log.md)); what they left (R22's 2,000 tinted placeables, and the
  game's solid draws of a material binding each chunk their meshes lay
  in, R9's 1,768 binds a frame) was done on 28 November: an area's
  meshes now lie together in the meshes' chunks and the tinted
  placeables' cost is under "The largest areas in full view" ([the
  frames note](research/notes_frames.md), 28 November). The command
  line's and Verify's (V15 to V17, C3, C4, M17, P19) were timed on 26
  November (`mg-module`'s `tests/timing.rs`, `mg-plugin`'s
  `tests/timing.rs`, `apps/mg`'s `tests/timing.rs`; three alternating
  rounds at load 10 to 30, the lowest, the median, the highest of nine
  runs, [the log](log.md)), and all held. The two that were left over a
  line are closed (28 November, [the log](log.md)): a second Find with
  the haks and the game over 45,000 blueprints (V15) took 1,952 / 2,169
  / 3,731 ms before the first fix, 54 / 77 / 112 after it, 29 / 36 / 41
  with the sort's rank looked up once, and 21.4 / 26.7 / 35.7 ms with
  the key lists still walked and sorted at each Find; they are now kept
  by the game's generation, the layers' fingerprints and the module's
  `names_revision` (a resource added or removed, not one set again), and
  a second Find takes 12.3 / 14.9 / 23.3 ms (fifteen runs in five
  alternating pairs; the rest is the walk of the 45,000 results kept and
  their sort, a Find's own work, not a frame's). Delete's question of 20
  areas in 5,000 (V16) took 29.8 / 39.0 / 58.7 s before the first fix,
  0.65 / 0.70 / 1.05 s after it, 0.35 s the first time and 0.12 / 0.13 /
  0.19 s after with the tag counts kept per index; the index's walk for
  the transitions (7 ms an area) is now a map of them by destination
  tag, made with the index: the first question of an index 148 / 189 /
  230 ms (was 309 / 324 / 449, the map's making, once for the index),
  the others 0.88 / 0.93 / 1.00 ms for the 20 areas. Rename of a script
  in 5,000 areas (V17) 21.4 / 23.1 / 40.1 ms before, 5.6 / 6.6 / 11.1
  after (the module's copy and the 255 references' rewrite, at the
  line), 2.3 / 2.6 / 3.2 ms in the quiet slot. A panel over 500 selected
  objects (C3) 389 / 411 / 564 ms before (it ran out of time), 3.5 / 4.3
  / 6.8 after, 3.1 / 3.4 / 4.5 in the quiet slot; 1,024 tiles 13.4 to
  2.7 ms, 2.4 / 2.5 / 2.8. A check of 2,000 fixes over 10,000 resources
  (C4) 1,752 / 2,262 / 3,114 ms before, 61 / 90 / 92 after, 28 / 30 / 33
  in the quiet slot (a job's thread, not a frame). `mg haks --usage` of
  20,000 creatures and 10,000 scripts (M17) 3.1 / 3.3 / 4.6 s before,
  1.4 / 1.5 / 2.8 after, 1.26 / 1.27 / 1.28 in the quiet slot, against
  0.94 / 1.0 / 1.4 and 0.82 / 0.85 / 1.3 for a small module, 0.71 / 0.72
  / 1.04 in the quiet slot (the process's own cost): +0.55 s (a command,
  no frame). Opening a project of 30,000 sources (P19) 272 / 289 / 522
  ms before, 230 / 239 / 255 after, 219 / 222 / 232 in the quiet slot,
  its walk for the files left out 117 / 118 / 214, then 69 / 71 / 78, 79
  / 80 / 83 (what is left is the folder's own walk). The quiet slot's
  confirmation of all (the quiet lock held exclusively, three rounds of
  the three files, the lowest, the median, the highest of nine runs):
  every number holds within a few percent of the earlier ones, and no
  entry is left for the command line and Verify. (The load average was
  11 to 20 all the same, from other sessions' builds outside the lock;
  the spreads are as tight as at load 10 to 30, which is what a calm
  machine would add little to.) The area editor's have theirs since 25
  November (`frame_perf::area_editor_at_scale`, [the log](log.md)); what
  they leave, timed in a quiet slot (26 November 07:10, the load 3 to 4,
  three runs): with 5,000 placeables selected, +0.54 to +0.80 ms a frame
  at rest (from +2.07; the Properties panel keeps its objects' places
  and counts their items anew only when they change), most of it their
  turning rings, 96 pieces each, now kept on screen while the view and
  the rings stand. Timed again on 28 November at the sprint's last
  commit against develop's 3459b143 (the load 2.5 to 9, five rounds
  alternated): all 5,000 selected at rest −43 to +58 µs over one (+59 to
  +105 at 3459b143; 0.80 to 0.95 ms against 0.79 to 0.91), within the
  line; at rest after a drag and its undo as before it (0.86 to 1.00 ms
  against 0.80 to 0.95: the 0.4 to 0.7 ms more is gone); a drag of all
  5,000 +954 to +1,199 µs over one dragged (+1,280 to +1,495 at
  3459b143, +2.1 to +2.3 ms on 26 November at a load of 10 to 15). Timed
  by its parts, what is left of the drag is each object moved along the
  ground, 0.8 ms (a third the walk through 5,000 objects, the rest each
  one's height at its new place, now asked of the faces near it,
  `mg_area::walk`'s grid, and its lift kept by its place, not in a map),
  posing the model's copy 0.1 and the boxes' copies 0.1. Left for its
  consequence: under the line would mean a drag not working out where
  each object stands on the ground until it is dropped (what is dragged
  floating or sinking under hills while it moves), or moving the
  objects' walk onto a worker a frame behind the pointer. Every tile of
  a hilly area selected, the camera turning: +808 to +931 µs (its
  outlines put on screen each frame), now −70 to +241, the outlines kept
  in the area and drawn in the picture (`Scene::outlines`). The Position
  menu's walkmesh items, timed with a `[bake]` (`frame_perf`'s "Position
  menu with [bake]", the scratch module copied as a project): 2,000
  selected opened it in 19.0 to 27.8 ms (each one's struct copied and
  its model's walkmesh read), now 8.1 to 8.6, as many frames at rest 7.9
  to 8.9 (a frame among them draws the area's picture: the menu's own
  part is under a millisecond; each row's walkmesh read once, the GIT
  looked at in place), and kept open +8 to +170 µs over its rest, its
  median +39, within (+129 to +229 before, from the run of the day
  before the change, `[bake]`'s menu worked out every frame). The
  blueprint editors' have theirs since 26 November
  (`frame_perf::blueprint_editors_at_scale`, [the log](log.md)); what
  they leave, timed in the same slot: Select Texture's first opening
  11.7 to 12.6 ms (from 27; 135,094 textures, their names sorted as
  numbers; 11.9 to 13.3 at 3459b143 on 28 November), 3.5 to 3.6 since
  (the game's names listed on a worker once a load order, the window
  shown at once and its list when ready), and a letter typed in its Find
  6.0 to 6.3 (within the budget: it looks among what the last filter
  found); Select Portrait's opening 4.8 ms with the install's
  portraits.2da (from 9.9) and 8.1 to 8.6 with 32,000 rows (from 18.8;
  the portraits' names gathered in one walk); an item's Appearance page
  of 999 icons opened in 8.75 to 8.87 ms (its icons' numbers 1.8, the
  grid 1.1 to 1.3, the rest the window's first frame); the Instances
  window of 100 creatures on its Feats page +90 (to 130) µs, its timers'
  remaining costs each under the line (Classes 20 µs, the inventory's
  rows 40); and the Appearance Gallery's drag to the end, its median 3.5
  (to 4.6) ms at 30,000 rows but worst frames of 10.4 to 14.0. Its
  pictures in sight were made in frames of up to 10.6 to 18.0 ms (28
  November, five rounds), not by their drawing (0.2 ms a creature, 1.7
  at most) but by letting go of the picture's models on the window's
  thread (5 to 9 ms each) and by pictures drawn again every frame while
  they waited for their textures (three in five draws thrown away): at
  the last commit 2.4 to 3.2 ms in 12 runs of 13 (one 8.6, the machine
  busier: half as many frames in its time; not seen again in eight runs
  alone) against 12.1 to 14.5 at 3459b143, all made in 0.28 to 0.36 s
  (0.34 to 0.43), their models let go of on a thread kept for it and a
  picture drawn again once the renderer has read or made something
  since. Drawing them on a worker's device is not needed for the budget.
  The editors' have theirs since 26 November
  (`frame_perf::editors_at_scale`, [the log](log.md)); what they leave,
  timed again at the final commit, three runs each, each view against
  its rest (the line 70 µs). Truly quiet (26 November 03:22 to 03:24,
  the load 3 to 5, the encoding job paused): `spells.2da` at its full
  width +58 to +82 µs over the same rows cut to the 26 columns in sight
  (at the line; the cells out of sight sideways are one place a run
  since 26 November; a run at 00:00, the processors idle but the load
  still 12 to 18, had read +194 to +330); Choose Model open over 82,856
  models +34 to +41 (within). At 00:00 (load 12 to 18): the raw fields
  view with an area's Placeable List of 3,000 opened, +79 to +80 µs over
  20, +62 to +91 at develop's 3459b143 (28 November, five rounds) and +6
  to +37 since: the view keeps its own set of the items open and passes
  over those out of sight in blocks (open ones out of sight had been
  taken as closed, their id looked up in the wrong scope); within then:
  a hak's Save with the large module open (the click 0.8 to 0.9 ms, its
  frames until saved 3.8 to 5.5 ms), the typed line (2.5 to 3.6 ms on
  the small module, 4.1 to 5.2 on the large), the Claims Table (+26 to
  +31 µs), the conversation's Search of 20,000 (+37 to +43 µs, Find's
  click 3.8 to 4.3 ms), Build Module's 20,000 (+11 to +22), Custom
  Content (−100 to +23), `nwscript.nss` (−2 to +5), the Variables window
  (+2 to +61), the module tree (−32 to −28). The NUI Creator's and the
  script editor's have theirs since 26 November
  (`nui_perf::the_creator_at_scale`, `NUI_VIEW` picks its groups, and
  `editor_perf::scripts_at_scale`, `EDITOR_VIEW`; [the log](log.md)),
  timed truly quiet at their final commit (26 November 03:22 to 03:24,
  the load 3 to 5; three runs), and the four that were over the line
  timed again at batch 5's (05:15, the load 2; three runs): the column
  of 1,000 rows +35 to +40 µs (+826 to +867 before), the combo of 10,000
  entries in Interact +3 to +11 (+160 to +197), a key a frame in Choose
  Image's Find +10 to +15 (+1.34 to +1.61 ms): the canvas keeps its
  layout, the pictures and strings the window names and Interact's check
  of its session from one frame to the next while the window is known
  unchanged (a quiet frame `end` found it unchanged in), Find looks
  among what the filter before it found, and a picture lingers 30 passes
  after it is last asked for (Design of 511 controls eight deep:
  settled, at the end). Within: two Creator tabs side by side (+13 to
  +23), Split source as a picture's name is typed (−0 to +3), the
  Bindings page of 60 binds (+10 to +11), the list's cell of 5,000 rows
  (+17 to +23) and New Bind open on it (+12 to +18), 2,000 findings
  (−127 to −109), Choose Image with a name typed (−35 to −25), Search
  Results of 10,000 lines (+4 to +10; the loaded runs' "over in every
  run" was the load), Open Script with All Resources (+1 to +9), the
  completion list at a huge script's end (+12 to +18), a plugin panel's
  choice of 2,000 options (+5 to +6). (M) (the review of November 2026,
  [its fixes](review-2026-11/fixes.md))

- **Anti-aliasing 16× on a GPU that takes it** (settled until someone
  with such a GPU reports, the owner's word, 2026-11-29): Options › Area ›
  Anti-aliasing offers 8× and 16× where every target's format takes
  them (since 2026-11-28, the owner's word "add"), and a soft particle's
  depth is read at 16 where the client's 16 reads it, as its 8 at
  (−3/16, +5/16) of a pixel (the sixteen samples' mean, a 32nd of a
  pixel up and left of the middle, moved there; [findings](findings.md),
  "A soft particle's foot"). The development machine's GPU (RADV on an
  RX 9070 XT, and its integrated one) takes up to 8, so 16×'s pictures,
  its depth read against the client's and its time are checked only by
  naga's validation of its shaders and the pattern's unit test
  (`the_sample_patterns_are_the_standard_ones`). (from the aa-8-16 work,
  2026-11-28)

- **A shader with an array of named uniform blocks falls back to
  Moonglow's** (by design, the owner's word, 2026-11-29; split off "The
  frame budget of the game's shaders", M3): a program whose uniforms
  can't be split falls back to Moonglow's shader, reported. Since
  2026-11-02 a block a program names besides its loose uniforms
  (`uniform Name { … };`) is split with them; what is left is an array
  of named blocks read by a variable's index (none of the 102 programs
  seen has one). Drawing that would need its blocks written for each
  draw (its own, its lights', its bones' and the frame's values in one)
  and bound at the draw's own offset, instancing off for it.

- **Heed's interiors' lighting: as the client draws it** (the wait for
  what he sees dropped, the owner's word, 2026-11-29): every area of his
  reports measured draws as the client draws it. His armourer
  (`hss_armourer`, the area he sent in October 2026 as still showing it:
  `tni01`, 60/170 by day, black fog of 5, the smithy's tile lights, no
  placeables) is within 0.1 to 1.6 of 255 of the client's picture from
  four cameras, the Shaders switch's two pictures the same, his file and
  the stock one built from it alike (`heed_armourer_look`; findings, "An
  area's ambient and diffuse beside its tile lights"); the one
  difference seen (the forge's fire dark for its first seconds after the
  area opened or changed) is fixed. Before it: a stock smithy's tile
  lights within 2.4 (`area_lighting_look`; his "tile lights don't show"
  was his placeables' light nodes, since lit); a `tin01` interior set as
  his within 0.7 to 1.5 at 60/170, 60/150, 255/170 and 0/0, the white
  ambient as flat in the client (`heed_interior_look`); his walls'
  custom pair fed `tverts2`/`tverts3` (up to 2.5.3) and lit as
  `fslit_nm` (findings, "What a custom shader gets of its mesh"). Since
  his area draws as the game draws it on stock content, what he sees
  comes from what his module loads over it (a hak's `tni01` models,
  textures or MTRs, a `lightcolor.2da`, a shader include) or is
  something other than the game's look. 2.13.1's lit check on his Vulkan
  (Radeon RX 580, AMD 25.5.1) drew its red mesh [212, 133, 133] through
  the game's `vslit`/`fslit` where this machine draws [204, 56, 56]
  (Moonglow's own shader too): exactly the stock program's color with
  `fNdotV` zero, the surface lit as if seen edge on (the Fresnel term at
  a grazing angle, environment specularity 0.29 for 0.04, the diffuse
  unchanged), which no uniform, texture, buffer or uninitialized value
  of Moonglow's here gives (all are written or zeroed; findings, "The
  lit check's pink on Heed's Vulkan"). The check then read the programs
  through the whole load order, his `override/` and `development/`
  included: a builder's `inc_lighting` there draws so
  (`a_builder_s_include_leaves_the_lit_check_to_the_game_s_own`). It
  reads the game's own copies now and its debug-log line names any copy
  the load order puts over them, with each shader's color. Which of the
  two it was is settled: Philos's RX 480 through AMD's Vulkan draws the
  same pink with the game's own copies (November 2026), so it is that
  driver on Polaris cards, and the pink is not what Heed reports of his
  interiors (findings, "The lit check's pink on Heed's Vulkan"). (Heed's
  reports, October 2026)

- **The NUI Creator's Design of 511 controls eight deep, +157 to +164
  µs a frame** (by design, settled 28 November from the review of
  November 2026's leftovers; +356 to +372 before its fixes): what is
  left is the 239 more containers drawn than the shallow window, a
  third of it their properties looked up, a sixth their hit areas and
  the rest their drawing; with no lookups at all it would still be
  about +105, and under the line would mean containers in sight without
  a hit area, which could not be clicked, dragged or dropped on.
  (`nui_perf::the_creator_at_scale`, [its fixes](review-2026-11/fixes.md))

- **Shadows** (moved here 2026-11-28, its last open part done): the area view draws the sun's and moon's shadows
  (2026-10-28: a shadow map standing in for the game's stencil volumes,
  laid as the game's shadow plane lays them, checked against the client
  in `shadows_look`; [the research note](research/notes_shaders.md) §G),
  and creatures' and lights' shadows (the Shadows button's menu, done
  2026-10-28); since 2026-10-30 also as the game's own stencil volumes
  (Shadows quality High: [the notes](research/notes_shaders.md) §G.2),
  beside the client in `high_shadows_beside_the_client`; their volumes
  made apart from the frames and kept by the renderer, let go of with
  their models, since 2026-11-25 ([the frames
  note](research/notes_frames.md)). Every creature in a lamp's reach
  casts at once since 2026-11-26 (Moonglow cast 16: a tile each of an
  atlas that grows now, up to 4,096 creatures; how many the client
  casts is not settled: 24 round one lamp post by eye,
  `batch6_light_shadow_ring`, the picture not kept; [the
  findings](findings.md), "Which lights cast the creatures' shadows:
  one by day, three by night"). A lamp's shadow is as dark in a bright area as in a
  dim one, as the client's, since 2026-11-28 (seen 2026-11-27 beside
  `batch6_player_light_shadows`: Moonglow darkened by the lamp's share
  of the light, 0.48 in a dim field and 0.11 in a bright one where the
  client's was 0.38 and 0.39): the client lays it by the floor's
  distance from the light along the ground, fading to nothing where its
  source is the light's `shadowradius` away, whatever the area's light
  or the lamp's color, at Fast and at High (`batch6_lamp_shadow_levels`,
  sixteen cases; [the findings](findings.md), "A light's shadow fades
  with the distance along the ground"; the reading it was found in
  drawn again: 0.42, 0.40 and 0.25 against the client's 0.39, 0.38
  and 0.21, dim and bright alike). A placeable's light is read from the
  loaded `fx_placeable01` since 2026-11-28, so an override of it
  changes the light and its shadows as in the client's (the shipped
  case held by `the_placeables_light_is_as_moonglow_takes_it`); and
  at High each casting light's volumes are counted and laid by
  themselves, so a shadow in two lights' reach takes its own light's
  fall, as the client's (`batch10_two_lamps`). And the distance is
  taken over the client's plane, a fan of nine triangles about the
  light, since 2026-11-28 (`batch10_plane_world`: the 0.02 the rule
  ran dark, each shadow now within 0.003). The commoner 10.5 m
  south-west of the lamp with a `shadowradius` of 25 or 30, darker in
  the replays than the fan gave, is the client's: its shadow lies on
  ground 1.78 m below its feet, and painted (`batch10_plane_world`,
  `MG_B10_SR=25`, 2026-11-28) Moonglow is within 0.0045 of the client
  there, at Fast and at High (the replays' place, fitted by the camera,
  was 5.9 m off). The client's dynamic placeables and doors cast the
  lights' shadows as its creatures do, and Moonglow's since 2026-11-28
  (by the owner's ruling of 2026-11-28, "placeable lamp shadows: match";
  `batch10_casting_lights`' `kinds`: a dynamic armoire's and a door's
  shadows from two lamps within 0.0016 of the client's at Fast and at
  High, a static armoire's none in both, each lamp post's from the other
  lamp and none from its own; [the findings](findings.md), "Every
  creature in a casting light's reach casts; one light by day, three by
  night"); where one object's shadows from two lamps lie over each
  other the darker is laid, as the client's, at High too since
  2026-11-28 (`overlap`; High had laid both, 0.221 too dark). Their cost (frame_perf's `lamps` with
  `FRAME_LAMP_PLACEABLES`, dynamic armoires on rings 0.6 m apart round
  one lamp post, 3440×1440, 4× MSAA, close up, Shaders on, the quickest
  tenth, against a build where creatures alone cast, in alternating
  runs, 2026-11-28): at Fast 0.43, 0.95 and 1.15 ms with 0, 20 and 100
  against 0.43, 0.44 and 0.47 (with a creature there too, whose shadows
  run the pass either way, 0.97 and 1.17 against 0.92 and 1.03 to 1.12: the
  first caster near a lamp costs the pass, about 0.5 ms, each more
  little; the maps of still objects are kept, none drawn again); at High
  2.8 to 3.0 and 6.6 ms against 0.44 and 0.48 (the pass about 1 ms, then
  the volumes' fill, each reaching the light's `shadowradius`: about
  0.1 ms a placeable at 20, 0.05 at 100; their volumes are kept already),
  as creatures' are (30 creatures 4.1 ms). A lamp post's light knows its
  post (`mg_render::PointLight::object`) and casts none of its shadow,
  as the client's: before, each post cast an unseen shadow from its own
  lamp, the pass running for it alone (0.46 ms at Fast, 1.0 at High with
  nothing else near).
  Settled by the owner's rulings of 2026-11-26 and
  2026-11-28 (the entry kept as their record):
  - at High each chosen light casts only the six placeables and doors
    nearest it, every creature still (the owner's ruling of 2026-11-28,
    "high cost for placeables: cap"; `mg_render::MAX_CAPPED_LIGHT_SHADOWS`):
    whether the client casts every one in reach is not settled (`ring`,
    twelve armoires round one lamp, one under 20 pixels and the
    commoner's unread), and Fast does here; with three lamps
    chosen and 100 armoires by each, their shadows at High take 0.7 to
    1.1 ms close up, 11 uncapped ([the findings](findings.md)); Moonglow
    Client caps the creatures too, six of their own nearest each light
    (`mg_render::Renderer::cap_creature_light_shadows`, off in the
    toolset; the owner's ruling of 2026-11-29), where of the
    client's (`creature_ring`, twelve commoners round one lamp) ten
    were read casting and two could not be read, so a limit of ten or
    eleven is not excluded;
  - the lights that cast are the client's (the owner's ruling of
    2026-11-28, "several lamps: read and match", which replaced that of
    2026-11-26, "each creature casts from its own nearest lamp"): by
    night its `max-casting-lights`, 3 as it comes, that cast shadows
    nearest the player, by day the nearest alone, each casting every
    creature in its reach; Moonglow takes the camera's target for the
    player and the area view's day or night
    (`mg_render::Scene::light_shadows_by_day`), at Fast and at High
    (`batch10_casting_lights`: of six lamp posts by night the three
    nearest the player, by day one; two lamp posts both by night, one by
    day; whatever the room, the lamps' height, the creature or the
    camera; Moonglow within 0.0025 of the client on each shadow; the six
    lamp posts' one lamp, `batch6_light_shadow_ring`, was by day; [the
    findings](findings.md), "Which lights cast the creatures' shadows:
    one by day, three by night"). (A light's
    shadow fades with the floor's distance from the light, as the
    client's, since 2026-11-28: [the findings](findings.md), "A light's
    shadow fades with the distance along the ground".);
  - High's volumes for the lights are not capped and not cut short:
    they cost their fill, about 0.1 ms a casting creature close up (30
    creatures under one lamp: 4.1 ms the quickest tenth; 100: 11.6 ms,
    over the 6.94 ms line, where Fast's maps take 1.2; 1,590 MHz,
    2026-11-26), since each creature's volume reaches to the light's
    radius. batch6's room (eight) is as before. Counted light by light
    since 2026-11-28 (a count and a darkening a casting light more, the
    darkening cut to the light's reach on the screen, the mask resolved
    once after them): under one lamp no change past the runs' own
    spread (frame_perf's `lamps`, each side run first and second, the
    clock left alone: 30 creatures close 2.6 to 4.2 ms the quickest
    tenth, whichever ran second the slower; 100, 7.0 ms both); with 16
    casting lights (`light_shadows_cost`, `MG_VOLUMES=1`) 2.5 ms a
    frame against 1.5 counted at once (the owner's word of 2026-11-28:
    kept). Kept as the record of the cost; since 2026-11-28 three lights
    cast at most, so sixteen no longer arise in an area.
  (Grass and the see-through meshes of tiles and static placeables,
  their solid and soft parts, take the shadows as the client's since
  2026-11-25: [the findings](findings.md), "Grass and a tile's
  see-through meshes take the shadows"; water takes none, as the
  client's, and a shallow pool shows the shadow on its floor through
  the water, as the client's, since 2026-11-26.)
  (The sun's and moon's casters cast from the faces whose front faces
  the light only, as the client's, since 2026-11-02: [the
  findings](findings.md), "A face casts the sun's shadow from its front
  only"; the city street under a low western sun lit but for its spikes
  as the client's, the ground at a cliff's foot lit, its shadows' pixels
  agreeing 0.80 with the client's where they agreed 0.62. The fade with
  the height between plane and caster that 8193.31 names is not seen:
  armoires raised 0, 1.5 and 3 m darken the ground alike, 0.44 to 0.49,
  and casters above the camera still cast, as in Moonglow:
  `reading_shadows_of_doors_items_and_heights`, 2026-10-29.)
  (The model viewer's model casts the sun's shadow on a ground under it
  that takes only shadows, its Shadow switch on, since 2026-11-02; the
  other previews draw none: settled by the owner's word, below. With
  Fade Geometry on, the faded roofs and upper walls cast their shadows,
  as the game's, since 2026-11-02.)
  (asked by the Domains of Dread module session and by a builder,
  Troubletcat)

- **Static see-through meshes of one alpha mean, by design** (moved
  here 2026-11-28 from "See-through meshes"): textures of one alpha
  mean (every opaque texture's is 1) are left in the client to
  `std::sort` over its whole static texture list, an order of no rule
  Moonglow can know (which textures the client has loaded, in its own
  order); Moonglow keeps their origins' order, so such pairs differ
  from the client in about half (`batch9_static_order`,
  `batch9_static_tiles`). Kept as it is: not matchable.

- **A builder's own haks over the NWSync manifest when newer** (the
  owner's word, 2026-11-27, "newer local wins"; was "A builder's own
  haks under the manifest" of PR #53's review): a hak of the module's
  list on disk, or its custom talk table (the project's own or the
  `tlk` folder's), whose file is newer than the manifest came here (the
  game's `created_at`, else when Moonglow's cache kept it), is read over
  the NWSync layer (`priority::HAK_OVER_NWSYNC`, 41) and taken from disk
  by `mg serve`, `mg test`, `mg nwsync-haks` and Test Module, and said;
  an older one stays under it, as in the game. Without an origins file
  the manifest is spread over the haks not on disk only. The rule lives
  in `mg_module::nwsync_content` (`OnDisk`, `mount`, `write_haks`).
  ([Build, verify and test](manual/09-build-and-test.md#nwsync-content-instead-of-haks))

- **An include's own `main`: Moonglow's entry point kept, and warned
  of** (the owner's word, 2026-11-26, "Compile: 1 (keep, warn)"; closing
  the builder's "41 changed" after Aurora's Build): a script that
  includes a file with a `void main()` of its own compiles, in Aurora
  8193.37, to the include's `main` (an `int StartingConditional()`
  script, or one that is only the `#include`; an include's
  `StartingConditional` likewise for a script with none), which in the
  game always fails as a condition (`engine_include_entry`). Moonglow
  compiles the script's own, or nothing for a script with none, and
  each such script is warned of in Compile All's log and `mg compile`
  (`mg_script`'s `included_entry`; `aurora_scripts::codegen_compiles_as_aurora_builds_it`
  holds the warned scripts to the ones Aurora builds otherwise).
  ([Scripts](manual/07-scripts.md), [findings](findings.md))

- **TGA textures compressed as read, PLT colored copies kept as RGBA8**
  (closing the performance audit's "TGA and PLT textures are
  uncompressed", 2026-11-25; kept off by the owner's word, 2026-11-25,
  shown the crops and the memory it would save): a PLT's layers meet in sharp edges between
  unrelated colors inside a 4×4 block, which BC blurs (up to 72 of 255
  in a picture of dyed armor, the trim and rivets dulled at 4×); a copy
  is made for each object's colors. The cost: an area of many creatures
  keeps its PLTs' memory (moonseabattle 156.7 MiB of textures, 45.2
  with them compressed). Compressing them without the loss would need a
  BC7 encoder. ([the frames note](research/notes_frames.md))

- **The previews' shadows: the model viewer's alone** (the owner's
  word, 2026-11-02): the model viewer's model casts the sun's shadow on
  a ground under it that takes only shadows (its Shadow switch, on by
  default); the pictures of the galleries, the palettes, a hovered
  row's preview and a tile's variants draw none, as they did (a
  creature or a dynamic placeable casts only onto tiles and static
  placeables in the game, and a ground under every picture would change
  them all). `the_shadow_switch_leaves_the_pictures_as_they_were` holds
  them pixel for pixel.
- **The grass is drawn across the whole area view, not faded with the
  camera's distance as in the game** (the owner's word, 2026-11-02): the
  client gives the grass's diffuse an alpha that falls with the tufts'
  distance from its camera, about `(32 − d) / 16` (0.94 at 17 m, 0.71 at
  20, 0.49 at 24: `batch6_grass_material`, [the findings](findings.md),
  "The grass's material"), its grass ending at its render distance; the
  area view's camera stands farther off (often 40 m and more), so the
  rule would leave most of the view without grass. Its places, sizes
  and count are Moonglow's own too (the field's mean color 0.1 of 255
  from the client's). Said in the manual's
  [differences](manual/12-differences.md).
- **The game client's clock's start** (`worldtimerTimeOfDay`; the
  shaders proposal's M1): Moonglow's clock starts at 0, by design: the
  client's starts from the machine it runs on, so no client's value is
  there to match. Read on 2026-11-02 in the client's code
  (`CWorldTimer`) and in runs with its clocks moved
  (`batch7_timer_origin`, `tools/nwclient/timeshift.c`; [the
  findings](findings.md), "The client's clock starts from the
  machine's"): its world timer is made as the game's services start (a
  second or so before the player enters the area) at 23:59:56 of a day
  of 5 minutes an hour (10,496,000 ms of 7,200,000) against
  `CLOCK_MONOTONIC`, and the module's minutes an hour, set as the module
  loads, change the day's length and not that offset: the timer is
  `(10,496,000 + 7,200,000 × ⌊the boot clock then / 7,200,000⌋ + the
  milliseconds since) mod the module's day`; the earlier batches' two
  values two hours apart were steps of the boot clock. A comparison
  reads the client's from its picture (`batch7_fountain_phase`).
  (settled in the deferred sprint, 2026-11-02)
- **The feminine talk table over NWSync** isn't published, as
  `nwn_nwsync_write` doesn't publish it, by design: the client never
  reads it for its own lookups. Read in single player (2026-10-29,
  `reading_feminine_talk_table`) and over NWSync (2026-11-02,
  `joined_nwsync_download` with `MG_NWSYNC_CLICK=1` and
  `MG_NWSYNC_FEMININE=1`: the feminine table published and downloaded
  beside the masculine one, the player a woman in the game): the client
  draws a line by StrRef from the masculine table for her, while the
  server's `GetStringByStrRef` with `GENDER_FEMALE` reads the feminine
  one from its own `tlk`. Getting there needed the server to keep its
  module loaded when the last player left: [the findings](findings.md),
  "A module reloaded when empty is advertised without NWSync".
  (settled in the deferred sprint, 2026-11-02)

- **The 2DA editor puts no row between others** (Delete Row takes any
  row away since 1.22.1), sorts no rows and edits no `DEFAULT:`, by
  decision: a row's number is what every other table, blueprint and
  script names it by, so a row put between others would move every row
  after it under what names them (settled in the deferred sprint,
  2026-11-01).

- **The custom palettes where a save differs from Aurora's, or sees no
  change** (settled in the deferred sprint, 2026-11-01; the rest of the
  entry was fixed then: the log). By choice: a save puts in order only
  the categories an entry went into and keeps the fields it doesn't
  know, where Aurora's puts every category in order and drops them, so
  that a palette no change reached is the same bytes (a commit shows
  only what the builder changed); a new entry for a talk-table name is
  its `STRREF`, as Aurora's Build writes it, where Aurora's Edit Copy
  writes the text; a module without a `palcus.itp` gets one made in
  full at a save, where Aurora writes the categories alone, empty (of
  use to no one until a Refresh). As in Aurora, by design: an entry
  made stale where Moonglow saw no blueprint change while the module
  was open (another tool while it was closed, a merge, an `mg` command
  without a game install, work recovered after a crash) stays until
  its blueprint next changes, Refresh Palette or Build (finding it would
  mean reading every blueprint at every save, which is what Refresh
  does); a module's own categories changed outside are taken in as
  they are; a hak's skeleton changed, or a hak's blueprints renamed or
  removed, leave the module's palette as its file is (Refresh Palette
  and Build make it anew; Remove from Palette takes one entry out); a
  blueprint of category 255 or of one the palette lacks is left out by
  Refresh Palette, as Aurora leaves it out. (El Grillo's and
  Jasperre's report, October 2026)
- **A project's plugin is allowed by a digest of its files, not by a
  signature** (the deferred list's "Plugins, beyond API 0.4", 2026-11-01):
  the digest says the plugin is the very one the builder allowed, which
  is what the question is about; who wrote it is the team's checkout,
  which the builder chose to open. Signing would need keys for every
  team and a way to trust them, for no more than the digest already
  holds the builder to. Kept with it, by the same decision: a no holds
  for the plugin's id in that project whatever it becomes (Manage
  Plugins allows it later); what its events were allowed (a folder, a
  yes) is kept by its digest, so a changed one asks again; `mg plugin
  run` runs the folder it is given, allowed or not (it is named on
  purpose); a project's plugin and one installed of its id share their
  settings of scope `user` (it stands in for that plugin, and the
  user's own values are the user's); a module kept in one file has no
  project, so no project plugins.

- **Which findings have fixes, and where** (the deferred list's
  "Plugins, beyond API 0.4", 2026-11-01): a fix is worked out when
  Verify runs and held to the resources being as Verify read them, so a
  change since asks for Verify again (a fix made on what nobody looked
  at would land elsewhere); its Undo now offers it again. The doctor's
  fixes are those whose answer is plain (`tag-unique`, `area-variables`,
  `var-runtime`, `static-transform`): `pc-faction`'s faction, a missing
  reference's resource, a model's or a tileset's repair are the
  builder's to choose, and a plugin's check may offer one that asks. Build
  Module's results are missing and unused resources, which have no fix
  but Mark as Used, there already; the tileset editor's faults are of a
  tileset being made, edited in its own fields. Fixes of different
  checks are made one at a time, or a check's all at once (Fix All).

- **What a resource's own events are not for** (the deferred list's
  "Plugins, beyond API 0.4", 2026-11-01): a save of what is no resource
  of the module (a hak's, a talk table's, a 2DA file's own editor) asks
  no plugin, whose events are of the module's resources; a script's Save
  puts its text into the module, and the module's save is asked; Build
  Module and `mg watch` write a build and a development folder, not the
  module; the custom palettes Moonglow makes again at a save are made
  from the blueprints a handler reads already. What a plugin makes
  itself fires none (or plugins would answer each other), and spawn
  points, the start location and an encounter's points are no placed
  objects. A handler of a placing, a paste or a making edits and logs:
  warning of or refusing what the user just did is the save's to do,
  where the Before saving window asks. A fix there is made one at a
  time, the save asked again on what it now is; "as it was" is as each
  file was last read or saved (a module kept in one file: as it was
  saved or opened, in this run), what the window can know. A handler is
  stopped between steps of its code: a call of the API is Rust code that
  runs to its end, and the time is looked at when it returns.

- **How a plugin's tests hold a job** (the deferred list's "Plugins,
  beyond API 0.4", 2026-11-01): a command's edits are held by the fields
  they leave, their count and the resources they change, not compared
  as an edit file (whose order and paths change with any refactoring of
  the plugin that makes the same module); a finding's message is matched
  whole, as a test of a check's words is meant to be; the game's data is
  the game `mg` finds, the one at a test's `root`, or the test's own
  `game/` folder, which is how a pipeline without the game tests what
  reads `ctx.game` (the game's files are never in a repository).

- **What a plugin's command is not offered on** (the deferred list's
  "Plugins, beyond API 0.4", 2026-11-01): a trigger's or an encounter's
  points and the start location are no selection in the window (a
  polygon is redrawn whole, Redraw Polygon; the start location is set
  where the area is right-clicked), so there is nothing of them to hand
  a plugin: it edits a trigger's `Geometry` through the trigger, and the
  start location through `module.ifo`. A conversation's line is not an
  entry of `ctx.selection` either: the conversation's tab menu has the
  commands for `dlg`. A palette's blueprint menu has no Properties to
  end it, so there the plugins' commands come last, by design.

- **A plugin's settings outside Undo, and a `path` it reads no file by**
  (the deferred list's "Plugins, beyond API 0.4", 2026-11-01): what the
  settings' form saves, and what a job sets, is not a step of Undo: the
  values are files outside the module (Moonglow's own, the project's
  `moonglow.toml` and `.moonglow/user.toml`), as Options are, and Save in
  the form, or the plugin's own command that sets one, is the asking (the
  form says beside each where it is kept; the log says what was set, and
  where). A `path` stays text to the plugin, which reads no file by it
  and still asks with `ctx.ui:open_file`: a value of the team's comes
  with the checkout, not from the user, and a plugin reading a file by
  it would read what the user never chose.

- **A geometry program beside a material's pair** (`customshaderGS` with
  `customshaderVS` and `FS`): the client runs it (one that emits nothing
  hid its card, `program_choice_in_the_client`, 2026-10-29); wgpu has no
  geometry stage, so Moonglow draws its own shader there and reports it.
  (Named alone, the client ignores it, and so does Moonglow since then.)

- **A creature's Equipment in a narrow window** (about 480 points, as
  a placed creature's Properties open beside the area) shows each slot's
  name over its item's beside a smaller icon, Equip over Remove; the
  longer slot names (Secondary Weapon or Shield, the creature weapons)
  are cut short there, whole in their tips. Kept: Aurora's inventory
  names no slot at all (a paper doll of icons, seen again in the
  capture of October 2026), so a name cut short with its tip says more
  than Aurora does, and the item's name, which matters more, stays
  whole in sight.

- **Seams between tiles:** drawn as instances, a sample on the seam of
  two tiles may show the other tile's floor (12 of 192 pictures, one to
  three pixels each): which of two floors that both cover a sample is
  drawn last was the order of the area's tiles, and is now the order of
  the draws. A mesh at a time (`Renderer::instancing` off) it is as it
  was.
- **Pictures for the rest:** waypoints have their flags as pictures;
  sounds, triggers, encounters and stores say what they are on hover, in
  a line or two (a store's and a sound's markers are the same for every
  one, and the others have no model).
- **Standard palette categories** can't be changed (the game's); only
  custom blueprints move between categories, as in Aurora.
- **Areas by name elsewhere:** areas are by name in the module tree, tab
  titles, Find Instance, the area transition's destinations and the
  references list; the log has ResRefs.
- **The Options tab** opens as wide as the window allows, where the
  other editors leave some of the area showing beside them; Enter is OK
  only while the pointer is over it.
- **Column headings** in forms' tables ("Base", "Total", "Sun", "Moon")
  keep the plain strong style; only section headings were made larger.
- **Scripts and conversations by name:** they have no names; the tree
  lists them by ResRef.
- **Copy… of a script** takes its compiled script along; its debug
  information (`.ndb`) is made when the copy is next compiled.
- **Deleting a prefab** isn't Edit › Undo's: the palette's Undo Delete
  puts back the one deleted last, until Moonglow is closed.
- **Compiling before export** needs the game's data (for nwscript):
  without it scripts go out with the compiled scripts they have, and the
  log says so.
- **Include files** aren't compiled on their own by Compile All, the
  build or Compile in the editor (they were, and one leaning on what its
  includer brings was reported as an error). Watched in Aurora since
  (Build › Build Module, Compile): it compiles every script, says
  nothing of one that only lacks `main`, and reports "Compile Error" for
  an include that leans on what its includer brings, as Moonglow did
  before this change. Skipping includes is Moonglow's own, kinder than
  Aurora and not like it, and kept by decision (2026-10-07); seen so
  again on 2026-10-28 (capture `script-compile`: Compile Error for three
  include files that don't compile alone, nothing for one that does). An include
  is still checked as you type, on its own, so one that leans on its
  includer shows an error there.
- **The grid seen from the area's edge:** red and plain as the view
  comes down (Aurora's is red from every side, and mostly lost in the
  ground from above), and drawn at the area's foot under raised ground.
  Looked at in Aurora on a raised plateau since, at a low pitch: its
  red lines show on top of the raised ground, at that ground's height,
  as Moonglow's do; none could be made out on the low ground in front
  (lost in the ground, as from above). Whether Aurora also draws lines
  at the area's foot under raised tiles could not be told.
- **A .mod beside a module folder on save**, as a builder says Aurora
  writes one for a module directory: on unless Options › General
  switches it off (the user's decision: a folder opened from elsewhere,
  a repository's source tree, gets a `.mod` written beside it unless it
  is off). A nasher project is left to Pack Target. Captured in Aurora
  since (`docs/findings.md`, A module directory beside its .mod): it
  writes the changed files into the folder and packs it into the `.mod`
  beside it, the old one kept as `.BackupMod`, as Moonglow does.
- **Clicking between tiles and objects:** a click on an object while
  tiles are selected goes to objects, and a double click on the ground
  to its tile. So a tile wholly under an object is selected by a box,
  not a click.
- **Behind things:** the rings and arrows are painted over the view, not
  hidden by what stands in front of them (as 3D editors draw theirs:
  left so).
- **A palette's rows are one line** (a builder: names with ResRefs and
  challenge ratings wrapped onto a second line in a narrow pane), cut
  short, whole under the pointer (the module tree scrolls sideways
  instead, as Aurora's does). Not an option.
- **The module tree and the object selected in the area:** the tree
  goes to it only where its area is opened out there; an area left
  closed stays closed. Asked for by the user (it was opened out and
  scrolled to on every selection, written to follow Aurora, whose own
  tree was not captured doing so). With several objects selected, or
  none, it stays where it is; there is no way to turn it off.
  (from builders' reports after 1.19.1)
- **The keypad's − and * in the conversation tree:** both − fold, and *
  typed either way (the keypad's, or Shift+8) opens everything under the
  line. egui 0.36.2 can't tell them apart: egui-winit maps `Minus` and
  `NumpadSubtract` both to `Key::Minus`, has no key for `NumpadMultiply`
  (the keypad's * comes only as the text `*`) and drops a key's location
  on the keyboard (`location: _` in its key event).
- **Names that fold alike, against Windows:** `Arboles`, `arboles` and
  `Árboles` are put in order by their text after the folded name ties
  (`mg_core::text::sort_key`), not as Windows' `CompareString` ties them
  (by accents, then case, at its second and third levels). Aurora's
  order of such names can't be watched here: it runs under Wine, whose
  `CompareString` is Wine's own collation, not Windows'. One order,
  the same whatever the names came in, is what the lists need. (Sacha's
  report, October 2026)
- **Escape in the conversation tree** hands its keys back, as the module
  tree's Escape does; Aurora's Escape does nothing in its tree (watched,
  2026-10-26). Moonglow's lists keep the keys from the area's view, which
  Aurora's tree has no counterpart of: this is the way to give them back
  without pointing at the area.
- **Backspace on macOS** deletes a conversation's line (Delete Line has
  the Mac's delete key, which is Backspace, besides Delete), where it goes
  to the line above on the other systems: a Mac laptop has no Delete key.
- **Bookmarks and folded lines across a change Moonglow didn't make** (a
  plugin's, the file changed outside it) follow their lines as they are
  found again: by each line's text and speaker and those of the lines
  owning it up to Root. Of lines alike in all that, the same number of them
  is taken in order, else only the one keeping its number; a line whose
  text the same change edited (and the lines under it) keeps its number
  only where its kind has as many lines as before. One not found goes, and the debug log says so. The
  editor remembers its own last 256 deletes to follow them exactly; a
  change further back is followed by finding the lines again, so the
  limit stays. Of two deletes that leave the same conversation (either of
  two lines alike), undo and redo follow the one done last.
- **Page keys in a NUI window's preview:** every text field of several
  lines has Page Down and Page Up (`widgets::page_keys`) but those of a
  NUI window tried in the preview (Interact), drawn as the game's: the
  game's own NUI text field of several lines takes neither (its caret
  stays, its text doesn't scroll; the arrow keys move it), tried in the
  client (`docs/findings.md`, "NUI text fields have no page keys").
  (from Sacha's report, 2026-10-21)
- **A script with both kinds of line end, changed a lot:** every line
  not changed keeps its own line end, by a diff of the lines; a run of
  changed lines too big for one table of the diff (2,000 lines each
  side) is cut at the lines each side has once, and the lines between
  are diffed the same way. Lines in a part with no line found once on
  each side and too big for the table, or past the diff's bound of work
  (16 million cells, so it takes a bounded time), are taken as changed
  in place, keeping the ends where they were. Two lines swapped count as
  one kept and one added (the added one takes the text's line end).
  (Jasperre's report, 2026-10-21)
- **Line ends of a line typed into a text of one line** are Aurora's by
  the kind of field (`docs/findings.md`, "Line ends"): plain in a
  localized string (descriptions, names, a conversation line's text,
  journal entries), CRLF in a `CExoString` (comments) and in scripts; a
  text that has line ends gives a line added its own (most of its
  lines'), and a one-line field (a Tag) keeps those its text has. Aurora
  also makes every line end of a blueprint's comment CRLF when it saves
  the blueprint, typed in or not; Moonglow keeps the line ends of what
  is not typed in, so that an untouched text comes back byte for byte.
  A hak's description (the archive's, not a GFF field; Aurora writes no
  hak) gets CRLF. (Jasperre's report, 2026-10-21)
- **Verify's `tag-unique` covers the project's patterns only:** no check
  of every duplicate tag (scenery shares tags by design). (S) (Settled in the triage of 2026-10-28.)
- **Verify's `var-name` with `undescribed` looks at the names only:** a
  variable described nowhere and not named as the project's is not
  said; variables set by scripts are not seen (Verify reads the module's
  resources). (S) (Settled in the triage of 2026-10-28.)
- **Overlapping tufts blend in another order:** a tile's tufts are drawn
  in no order of place (so that the first of them are spread over the
  tile, for the levels), not face by face: the same tufts in the same
  places, but where two overlap their fringes blend the other way round
  (1.3 % of a close view's pixels differ by more than 12 of 255). (S) (Settled in the triage of 2026-10-28.)
- **The camera's height** is each view's and lasts until its tab closes.
  (Lighting and Sound Ranges are kept: a view opens as they were last
  left, and one already open keeps its own.) (S) (Settled in the triage of 2026-10-28.)
- **The start location's marker** is still drawn over the view, not
  hidden by what is in front of it, as the selection's boxes and the
  outlines of triggers and encounters are by design. (S) (Settled in the triage of 2026-10-28.)
- **Plugins writing into a folder, and acting on events** (plugin API
  0.3): `folder:write` into a folder the user chose, with their leave,
  and `mg.on` for a module opened or saved. Not done: a file goes into
  the chosen folder itself, not into a folder inside it (a project's
  `src/` tree of folders is chosen one folder at a time); no copy of a
  replaced file is kept; a script's own Save is no save of the module
  and fires none (a resource's own events, around a module's save, came
  with API 0.4: above); what an event was allowed is kept between
  runs by plugin and version (the settings' `plugin_grants`; a
  plugin's own settings came with API 0.4, above); `mg plugin run
  --event` runs an event by hand, and `mg watch` and `mg build` fire
  none; an event's handler that asks a form asks it at every save. (S
  each) (Settled in the triage of 2026-10-28.)
- **The Spells page against Aurora** (watched in Aurora: see
  [findings](findings.md), "Aurora's Spells page"; Moonglow has its
  Meta-Magic list, casting levels and counts by metamagic now). Left
  different on purpose: the levels show how many the class may have
  ("Level 1: 2 of 3") where Aurora's summary has the bare level, the
  spells known or prepared are beside the list rather than a count on
  every row, and a spell whose casting level would pass 9 can't be
  prepared (Aurora lists it at 10). Not seen: what Aurora writes for a
  spell prepared with two metamagic feats, which its list can't choose.
  (S) (from builders' reports after 1.16.2) (Settled in the triage of 2026-10-28.)
- **Claims are not checked against who commits:** the hand-back's CI
  check (a pull request touching areas its author didn't claim) is the
  team's script's; Moonglow knows the builder by the code they set, not
  by their git identity. A code is not reserved to one builder: one that
  already holds claims is only warned of when set (Builder Code, `mg
  builder-code`). (S) (Settled in the triage of 2026-10-28.)
- **The claims table is a 2DA only** (the hand-back proposal's own
  choice): a TOML or CSV table isn't read; a codepage other than UTF-8
  isn't considered (the table is ASCII in practice). (S) (Settled in the triage of 2026-10-28.)
- **Verify's merged-area checks read the table only:** an area merged
  with no Tag recorded is held to its ResRef alone; the hand-back's
  check against the merge base (a Tag changed since `main`) is the
  team's CI's, as git is not Moonglow's. (S) (Settled in the triage of 2026-10-28.)
- **The conversation tree's letters on Windows:** Aurora was watched
  under Wine, whose tree control is Wine's own (findings, "The
  conversation tree's letters and Escape"): there the same letter typed
  again quickly stayed on the first row beginning with it, and how long a
  pause starts the letters over is Wine's. Moonglow goes round the rows
  beginning with the letter and starts over after a second, as asked;
  Aurora on Windows wasn't watched doing either. (S) (Settled in the triage of 2026-10-28.)
- **Inserting or removing lines in the middle** isn't offered: it
  renumbers every later line, and their users would have to be
  renumbered with it (Find References finds them now: the entry above;
  the renumbering is not written). (M) (Settled in the triage of 2026-10-28.)
- **`mg 2da-diff` and `mg tlk-diff`** compare and merge by row number
  and column name (line number for a talk table). Not done: an edit
  file takes the table whole (`set_resource`), since edit files have no
  change for one cell; a row is its number, so a row inserted in the
  middle reads as every row after it changed, and two rows added under
  one number are a conflict to be settled by hand (no renumbering, which
  would need every reference to the row changed too); a talk table's
  merge takes a line whole (its text, sound and length together); a
  feminine table is compared as a file of its own. (M, M, S, S) (Settled in the triage of 2026-10-28.)
- **The Aurora UI inventory's hand-made parts:** its inputs are made
  from the installed game now (`tools/aurora/uiinv/inputs.py`), but
  twelve StrRef table offsets and the mappings in `mapping.py` were
  settled by eye for one build of the toolset (26c6e573, 89.8193.37):
  another build needs them looked at again (the generator warns). (S,
  when the toolset changes) (the documentation audit of 2026-10-12) (Settled in the triage of 2026-10-28.)
- **A brush's right click is the tile menu,** not Aurora's putting the
  brush down (Escape or the menu's Put Down does); Select Tiles is in
  the Tiles palette too, but isn't turned on by choosing the Tiles
  palette (Aurora's Terrain tab doesn't, and objects are still worked on
  with it shown). Out of Select Tiles, a right click on the ground with
  no object there starts the area's menu with the tile's items, whatever
  objects are selected; Delete there is still the selection's. (S)
  (from a builder's tile feedback, October 2026) (Settled in the triage of 2026-10-28.)
- **A click is on the model, not its box:** an object with a model is
  picked where the pointer's ray meets its triangles (at rest: a creature
  mid-stride is picked where it stands still), so a click through the
  empty part of a wide box reaches the trigger or the object behind;
  where the ray meets nothing so, the nearest box passed through is
  taken, so a thin post is still clicked beside. Aurora's own picking
  wasn't measured. Things without a mesh (markers, an emitter alone) are
  picked by their boxes still. (S) (from builders' reports after 1.14.1) (Settled in the triage of 2026-10-28.)
- **A refused tile step out of Select Tiles and with no brush** (the
  area's own right-click menu on the ground) flashes the tiles red and
  says why in the log, not on the status line, which shows the objects'
  line then (a notice there would stay after the brush or the mode that
  set it is gone). (S) (from Jasperre's tile feedback, October 2026) (Settled in the triage of 2026-10-28.)
- **An area full of far-reaching lights:** the Txpple pack's light-node
  placeables have multipliers of 6 to 10, so a "15 m" one reaches 300 m
  (as in the game), and every mesh of an area of them is lit by up to 32
  lights, as the client lights it. In The Domains of Dread's woods
  (`game_shaders_frames_at_144`, `FRAME_TDOD_LAMPS`) seen close with the
  game's shaders: 2 lights, 4.7 ms of CPU and 2.3 of GPU a frame; 20 of
  those placeables, 4.3 and 3.0 (within the budget); 100, 7.0 and 8.0
  (over it: each fragment adds 32 lights). A light's reach isn't
  shortened for the frames: what a light past the 32 adds is the
  client's question too. (S–M) (Settled in the triage of 2026-10-28.)
- **An object's light nodes, as it stands:** the light nodes of an
  object's models (its base's and its parts', a held torch's) are taken
  where they are at the start of its idle animation, with the colour,
  radius and multiplier keyed there: a light an animation moves, flickers
  or turns on and off (a lamp's "on" and "off" states keying its light's
  colour) is drawn as it is at that moment. A part's light nodes are taken
  in the part's rest pose. The model viewer's **Lights** shows the base
  model's light nodes (animated), the appearance's light and, since
  2026-11-10, its parts' (a tail's effect's) as they stand. Since
  2026-10-30 the area view plays a dynamic placeable's base model's
  light keys (`point_lights_at`), which Custom Light's flicker
  (2026-11-25) shows by. (S) (from Troubletcat's and Heed's reports, October 2026) (Settled in the triage of 2026-10-28.)
- **Moonglow draws the rooms the player can't see:** in an interior the
  client draws only the tiles the player's tile sees (the tileset's
  visibility); the area view draws every tile, as Aurora does. Comparing
  pictures with the client's, the prison's main floor and a `tdm01` mine
  were 13 to 15 of 255 away for this, their lighting alike. (S) (Settled in the triage of 2026-10-28.)
- **Tile appearance and rotation:** Next and Previous Tile Appearance
  step through the tiles that fit by their index in the tileset (Aurora
  has no such step to compare with; its Shift + right click cycles the
  tiles and their turns together, as Refine Tile does); the new tile
  gets fresh lights, as a painted one does, not the old tile's colors.
  Rotate Tile turns a tile only where the same tile still fits, and
  refuses elsewhere: it doesn't turn the terrain under it (that would
  repaint the neighbors), and whether Aurora or the engine has a turn
  for a placed tile was not looked into (the engine draws any
  `Tile_Orientation`; a tile turned against its neighbors' terrain
  would show seams). A tile at any turn, whether it fits or not, is put
  in with Tile Properties' All tiles and its Turn (issue #29); the steps
  themselves stay fit-only. (S) (from a builder's tile feedback,
  October 2026) (Settled in the triage of 2026-10-28.)
- **Tile Properties' lights and loops from the model:** a model not
  found (or not readable) falls back on the tileset's flags, which say
  every light and loop; a tile model's `animloop` animations from a
  supermodel are not looked for (the game's tile models have none).
  (Its discard question is gone since Tile Properties became the Right
  Dock's panel, M4's U5: there is no OK, Cancel or close to ask about.)
  (S) (from Jasperre's tile feedback, October 2026) (Settled in the
  triage of 2026-10-28; restated by M4's U5 review, 2026-11-15.)
- **Uniforms a script sets:** a custom shader's uniform that a module's
  scripts set in the game (`SetMaterialShaderUniformInt`,
  `SetMaterialShaderUniformVec4` on an object that isn't static) shows
  the MTR's value in the area view, which runs no scripts. (S) (Heed's
  report, October 2026) (Settled in the triage of 2026-10-28.)
- **Which tiles are a group's is worked out, not recorded:** the area's
  file doesn't say what a group placed, so a tile is a group's when the
  tileset lists it in a group (`TileIndex::is_grouped`), and the group is
  whole where its tiles stand at their places, turned and raised alike
  (`TileIndex::group_at`). What is left of a group cut by an earlier
  edit (or by Aurora's Delete) is still locked tile by tile: only the
  Eraser (which takes such a tile alone) or the option changes it. A
  tile listed in two groups is taken for the first that stands whole
  there. Groups placed with Aurora's Delete applied to them were not
  surveyed. (S) (from Jasperre's tile feedback, October 2026) (Settled in the triage of 2026-10-28.)
- **Item costs:** Additional Cost keeps Aurora's limit. The game prices a
  created item itself, as Moonglow computes the stored Cost (see
  [Findings](findings.md#created-items-are-priced-anew)), so nothing seemed
  to need it. (S to check) (Settled in the triage of 2026-10-28.)
- **Animations step 25 times a second** (`ANIMATION_STEP`, 40 ms) while
  only they move; before, they stepped with every frame the window drew
  (20 a second left alone, 144 with the pointer moving). A setting, or
  every frame once the picture is cheap enough. (S) (Settled in the triage of 2026-10-28.)
- **Tokens by language:** a language's own tokens are read from the
  install's `lang/<code>/data/ovr/stringtokens.2da` (Polish has one);
  a hak's or module's `stringtokens.2da` isn't per language. Token…
  puts the token where the caret was last in the text (in place of a
  selection), or at the end if it was never there. (S) (Settled in the triage of 2026-10-28.)
- **Locks kept apart in projects only:** a module folder still writes
  `MG_Locked` into its area files (binary GFF, so no line diff), and a
  `.mod` keeps it as before. A project's locks live on one machine
  (Moonglow's data folder), not in the checkout; an object moved by
  another program or `mg` loses its lock where it can't be found again
  (by list place, blueprint, tag and position). (S) (Settled in the triage of 2026-10-28.)
- **Interact does not run the window** (stated in the manual): handlers
  are NWScript and run only in the game, so event timing, and the
  game's own layout solver, are seen only in Test Module. (L, if at
  all) (Settled in the triage of 2026-10-28.)
- **Nothing short of the game proves a window** (`apps/mg/src/nui.rs`,
  `crates/mg-nui/src/validate.rs`): `mg nui validate` and `generate`,
  like the checks and Build in the editor, check the document and
  compile its scripts; that the game builds the window and draws it as
  previewed is seen only in the client (Test Module). (L, if at all) (Settled in the triage of 2026-10-28.)
- **Resizing leaves bound and template sizes** (stated in the manual;
  `crates/mg-ui/src/nui_view/design.rs`): a resize gesture does not
  replace a dimension that is a bind, and a list template's cell gets
  its width in the cell's settings or the JUI source, not by a handle.
  (S) (Settled in the triage of 2026-10-28.)
- **Portraits, music and ambient sound** in folders (not haks) aren't
  gathered; they go in a hak first, as with `nwn_nwsync_write`. (S) (Settled in the triage of 2026-10-28.)
- **A picture of a model that emits** is drawn four seconds in, framed
  with its particles (a flame is small under its smoke). (S)
  (from builders' reports after 1.10.1) (Settled in the triage of 2026-10-28.)
- **Inventory lists:** a store page or inventory lays out the rows in
  sight and builds their icons only (the persistent world's store, 449
  items on its first page: 30 ms to show where it took 0.4 s, 0.5 ms a
  frame where it took 6.3). A row's height is its icon's, known once
  it has been in sight: until then the rows out of sight take the
  middle height of those drawn, so the scroll bar's size is a guess
  that changes as the rows are seen, and a jump of the scroll bar lands
  among rows by those guesses (the rows in sight are drawn as before).
  The list still goes through every row a frame, to count the room of
  those out of sight. (S) (Settled in the triage of 2026-10-28.)
- **Aurora's keys Moonglow lacks:** Plot Wizard (Ctrl+Alt+P; no plot
  wizard), Refresh (F5: it is the script editor's Bookmark here, and a
  key of the whole window would take it from there; Reload Resources
  can be given a key in Options), and the script editor's Save As
  (Ctrl+Alt+S, now New Script's). (S) (Settled in the triage of 2026-10-28.)
- **Not every key:** text editing, Escape and Enter, Copy, Cut and Paste
  (Ctrl+C, X, V and the classic Ctrl+Insert, Shift+Delete, Shift+Insert),
  Delete in the area view, the script editor's numbered bookmarks, and
  mouse bindings (drags, Ctrl+click) are fixed. (S) (Settled in the triage of 2026-10-28.)
- **A cut-out lit from behind, by Moonglow's own shader:** the game's
  programs at High Quality light a cut-out's kept texels below opaque
  (its edges) through from behind (`inc_lighting`'s translucence: the
  light behind times one minus the alpha), and the client draws the
  light line that makes along a backlit cut edge (the Domains of Dread's
  dire wolf, `dd_n2e_wolfdire`, in the area view; `creatures_look` with
  the wolf, gone with the translucence defined away; held by
  `a_backlit_cut_out_s_edge_is_lit_through_by_the_game_s_programs`).
  Moonglow's own shader lights it so too since 2026-11-02 (a cut-out's
  alpha, the mesh's times the texel's, weighs the light from behind
  though it is drawn solid: `batch6_cut_out_lighter`'s disc of mesh
  `alpha 0.5` 156 of 255 as the client's, where it was 126). With The Domains of
  Dread's `inc_lighting` (a wrapped diffuse, N·L never below 0) there is
  no translucence; what shows there is the fur card lit otherwise than
  the normal-mapped body under it, which the client draws too. Also left:
  the game's programs are made for High Quality whatever the user's
  `settings.tml` says (at Performance, the game's default, there is no
  translucence nor light softening). (S)
  (from the Domains of Dread's report on the wolf's edges in the area
  view, 2026-10-22; seen in the client) (Settled in the triage of 2026-10-28.)
- **Compiled on saving the module:** with Automatically Compile Scripts
  on Save, File › Save compiles the scripts whose text it stores (only a
  script's own Save did; a builder found scripts left uncompiled). A
  script saved earlier and never compiled is not caught by it (Compile
  All is); one the external editor saved is compiled when its text is
  next stored here. (S) (from builders' reports after 1.16.1) (Settled in the triage of 2026-10-28.)
- **Find In Currently Open Scripts** searches the scripts whose editors
  hold their text, which includes one closed with text typed and not
  saved. (S) (from builders' reports after 1.16.2) (Settled in the triage of 2026-10-28.)
- **Programs Moonglow starts:** the game (Test Module) and the external
  script editor are waited for on a thread each, so they leave no
  "defunct" process; checked on Linux only. (S) (Settled in the triage of 2026-10-28.)
- **The sample is fixed:** an everyday run sweeps the same sixth of the
  modules and tenth of the resources each time; what only the rest
  holds is seen before a release. A sample that moves with the date
  would cover everything over a week, at the price of failures that
  come and go. (S) (Settled in the triage of 2026-10-28.)
- **Placed objects posed again on each redrawn frame**, static ones too,
  and the animation's node maps made again per pose: 0.3 ms of a frame
  for 416 objects, so left. (S) (Settled in the triage of 2026-10-28.)
- **The Flatpak and the update check:** its sandbox has no network
  (`finish-args` lacks `--share=network`), so Help › Check for Updates…
  in the Flatpak asks nothing and says to update it with Flatpak (the
  owner's choice: no network asked for one request). Builds from source (`cargo run`, a distribution's
  own package) aren't told apart: they check as the AppImage does. (S)
  (GitHub issue 28) (Settled in the triage of 2026-10-28.)
- **Edit on a script that doesn't exist** makes it and says so in the
  log; Aurora shows a message box first ("Resource not found. Creating
  new script."). A mistyped name makes a script (Undo takes it back). (S) (Settled in the triage of 2026-10-28.)
- **The ring over another object:** a click on the ring picks the
  object under it, but a drag from there turns the selection: an object
  under the ring's line can't be dragged from there while the selection
  lasts. (S) (Settled in the triage of 2026-10-28.)
- **Minimap pictures** for a tileset without them are made by the
  tileset editor's Render Minimap Pictures (an area's Export Minimap
  writes the pictures the tileset has): they have Moonglow's renderer's
  look (lit models, as in
  the area view), not the game's painted look; and models must be
  readable (beside the `.set` or in the game data). (S–M) (Settled in the triage of 2026-10-28.)
- **The terrain brush's cancel** leaves out the right click
  (`terrain_mode.rs:543`), where five others take it: a right click
  turns a group there. (S) (Settled in the triage of 2026-10-28.)
- **No one question for every tab with unsaved work** (GitHub issue 15's
  tabs by the keyboard): closing tabs together asks nothing of its own;
  only a hak's and a tileset's editors have work of their own to lose,
  and each asks for itself as it closes. (S) (Settled in the triage of 2026-10-28.)
- **`mg serve --restart-on-change`** looks at a file's size and time
  twice a second, and at a folder six levels deep (no file-system
  notifications). (S) (Settled in the triage of 2026-10-28.)
- **`mg serve` and Beamdog's master server:** the server looks the
  master server up at its start even when not listed (`-publicserver
  0`): `mg serve` does not cut its network off, which would take a
  sandbox of its own. (S) (Settled in the triage of 2026-10-28.)
- **An external compiler and what is remembered:** with an external
  compiler chosen in the window, the window and `mg compile` (always
  the built-in compiler) do not share what they remember of the
  scripts they compiled: it holds for one compiler. (S) (Settled in the triage of 2026-10-28.)
- **`nwnsc` and the haks' scripts:** scripts in haks reach
  `nwn_script_comp` through `{haks}` (its `--erfs`); nwnsc has no such
  option. (S) (Settled in the triage of 2026-10-28.)
- **`mg areas`, what it doesn't set:** names, tags and comments, which
  are each area's own (Edit Areas Together doesn't offer them either;
  `mg replace` changes text in names; a name in one language would
  need a language to be given), nor list fields one by one (an ARE's
  tiles and `Expansion_List`: a tile's own lights aren't set;
  variables are `--var`'s, in the GIT where the game reads them). Copy
  This Page to Every Area (Visual's) gives an area of another
  scheme the first's tiles' lights picked anew; an area of the same
  scheme keeps its own, and the first area's own picks aren't copied
  tile by tile (the areas' tiles differ). (S) (Settled in the triage of 2026-10-28.)
- **A plugin's talk table and its feminine table** are two files, as the
  game keeps them (`dialogf.tlk`, `NAMEf.tlk`): `mg.tlk` reads and
  writes each as a talk table of its own, and nothing pairs a line with
  its feminine line. (S) (Settled with the rest of "Tables for plugins",
  done in the deferred sprint of 2026-10-28: it is the game's format.)
- **The plugin API's `place_group` ignores Options › Area's freed group
  tiles:** it keeps its documented way (over part of another group, that
  one goes whole), so a plugin's strokes keep groups whole whatever the
  builder's option. (Settled 2026-10-29, when the window's freed strokes
  were checked in the engine.)
- **A mesh reading the framebuffer's copy without `sample_framebuffer`
  gets this frame's copy, not the frame before's picture:** in the
  client a solid or `transparency 1` mesh whose program reads
  `texFBColor` reads the frame before's finished picture (its additive
  meshes in it: `reading_copy_order`, 2026-11-26), where Moonglow gives
  it the copy the water reads, made after the see-through meshes' solid
  parts. Not built: no program the game or The Domains of Dread draws
  reads it so (shiny water and `sample_framebuffer` meshes read this
  frame's copy, particles a depth copy without the water, as Moonglow's
  do), and it would take a second pair of copies the size of the view
  (40 MB at 3440×1440, 6 MB at 1024×768: a color and an `R32Float`
  depth texture of 4 bytes a pixel each) for every view, a
  copy a frame, and still nothing for a picture drawn once (a thumbnail,
  a preview), which has no frame before. (Settled with the deferred
  entries "The framebuffer's copies" and The Domains of Dread's
  fountain, 2026-11-26; left unbuilt: the owner's word, 2026-11-26.)
- **What stays with Moonglow's own shader with the Shaders switch on:**
  the sky's fade, unlit markers, shiny water without the targets'
  framebuffer copies (thumbnails, previews), textures that only ripple
  (a procedure the engine runs on the CPU) and skins of more than 64
  bones (the game's own `MAX_NUM_BONES`). (M1, 2026-10-21)
- **Keyholing is compiled out** (`KEYHOLING_ENABLED 0`) of the game's
  programs: the editor has no player. (M1)
- **The game's uniforms the editor has no source for** are the game's
  defaults or zero: `vColor`, `vStaticLightDir` (`staticLighting` 0,
  as the client has it at fragment lighting), the weather (clear: the
  game rolls it from the ARE's chances as it runs), wind sources,
  targeting, and the script uniforms (`scriptableFloat*`, `scriptableInt*`,
  `scriptableVec*`) but `scriptableVec1` of an area with The Domains of
  Dread's `tdod_wallpaper` (`mg_rules::tint`, 2026-11-06), as no server
  sends the editor any (a client hands its server's values to
  `mg_area::View::script_uniforms`, 2026-11-27); the model viewer and previews have no
  module (noon, two minutes an hour); `cameraViewAngle` is the editor's
  field of view. (M1)
- **A program the renderer can't take falls back** to Moonglow's own
  shader, reported once (the log, `Renderer::game_shader_failures`, the
  log pane): more than one uniform block a stage, storage buffers, 3D or
  array textures, more than 16 textures a stage. (M1)
- **An instance drawn see-through** (a blueprint about to be placed, a
  tile preview) draws with Moonglow's own shader even when its material
  names a pair: the ghost is the editor's, which the game has none of.
  (M2)
- **`texture8`-`texture15` of a material are white** to its programs
  (Moonglow keeps eight slots): no shader of TDoD's reads past
  `texUnit6`, and none of its 18,146 materials, nor the game's 7, names
  one. (M2, checked in M4)
- **The two-part see-through split cuts a custom shader's alpha at
  0.95**, as it does any mesh's: every fragment program of The Domains
  of Dread writes the stock opacity (`fs_plt_hair` its texture's alpha),
  none an alpha meant otherwise (read 2026-10-29). (M2)
- **The model viewer's area for the shaders is outdoors without wind**
  (`areaFlags` 0): it has no area, so an interior-only effect (TDoD's
  roofs) shows as outdoors there. (M2)
- **Moonglow's own shader draws as the client does** since M4 (both
  paths): a texture's `bumpyshinytexture` reflects nothing (water keeps
  it for Moonglow's own water); maps named without a render hint are not
  read; a DXT1's transparent texels are black, opaque; a 32-bit TGA all
  opaque is solid; every lit mesh reflects the area's map where it has
  none of its own; `default` in appearance.2da's `ENVMAP` is the area's
  map (`chrome1` without an area), in placeables.2da's `Reflection`
  `chrome1`. (M4, each read from the client)
- **A pair drawn both with and without `NO_DISCARD`** is compiled twice
  (TDoD: 26 programs, 22 before): the cost of the engine's choice made
  per mesh. (M4)
- **The shadows in two qualities** ([notes](research/notes_shaders.md)
  §G.2): Fast (the default), a shadow map standing in for the game's
  stencil volumes, its edges a texel of the map soft (stepped up close
  in a large area seen to its far side); and High (Options › Area ›
  Shadows quality, and the Shadows button's menu), the game's own
  stencil shadow volumes, as the owner asked on 2026-10-30. Settled
  2026-10-28 as the map alone; rewritten 2026-10-30 for both. In
  either, a caster that isn't closed (an edge of three faces or more)
  casts its faces' shadow, no spike, as the client (89.8193.37) drew
  the wiki's "finhead".
- **Lighting off against Aurora:** Aurora's Use Area Lighting off draws
  the textures unshaded at full brightness (no side darker than another;
  shadows still drawn; captured 2026-10-29, `target/test-output` shots
  of the wave 1 probe); Moonglow's working light is white and even with
  a little from the sun's side, so that shapes read: close enough, kept.
- **Static and the transform elsewhere:** ticking Static takes a placed
  placeable's visual transform off in its Properties and Make Static, as
  Aurora does; `mg set`, `mg apply`, a plugin and Update Instances set
  fields as given and keep an object's transform, and Verify warns of a
  static object with one (`--fix static-transform`). Aurora drops a
  visual transform from every blueprint its Edit and OK writes, static
  or not, and from a static placed placeable at every area save
  (captured 2026-10-29, `captures/wave1/static-bp.mod`,
  `pal2-vtdyn.mod`, `area-saved.mod`): Moonglow keeps what files have
  (lossless editing).
- **Delete takes a whole group by default,** where Aurora's Delete takes
  the tile alone and leaves the rest standing (the option gives
  Aurora's). Pasted tiles over a group are refused, as Aurora refuses
  them (captured 2026-10-29: "Pasting tiles to current area failed.
  There was a feature or a group within the region…").
- **The areas' sweeps walked five times:** the corpus tests `areas`,
  `hlsl`, `minimaps`, `object_walkmeshes` and `tiles` each walk every
  module's areas (`area_common::each_module`), sharing the module's
  set-up, not the walk, as the renders hold the GPU and the others read
  each area differently; no walk of the five together. (Settled by the
  owner, 2026-10-29.)
- **Undo chosen in Quick Open, with a script in front,** is the module's
  (the field has the keys), where Edit › Undo, the Top Bar's Undo and
  Ctrl+Z are the script's while its editor has the keyboard. Ctrl+Z typed
  in the field is the field's own (M3 T8's review). (a builder's report on
  1.25.1, of the Command Palette Quick Open took the place of in M3 T8)
  (Settled by the owner, 2026-10-29.)
- **A module's files changed outside, read on a thread of their own**
  (`mg_module::outside`), leave the files' memory in that thread's
  allocator arena: the process keeps about 200 MB more after a 970-file
  pull on Linux (25 MB with `MALLOC_ARENA_MAX=1`; it is reused, not
  leaked). (Settled by the owner, 2026-10-29.)
- **Advanced Search's Appearance** covers the 2DA rows a field names
  (creatures, placeables, doors, waypoints, items' base types); items'
  model parts and colors, portraits and sound sets are found through
  Any field. (Settled by the owner, 2026-10-29.)
- **A module's categories in its own order:** the palette and the
  `palcus.itp` built on save keep the order a module's own skeleton has
  (a builder's arrangement, kept until Aurora saves the module). Aurora
  shows every level by name whatever the files' order and writes the
  `palcus.itp` back in name order on Save As (captured 2026-10-29,
  `captures/wave1/pal2-saveas.mod`); Moonglow keeps its own by the
  owner's decision. (Settled by the owner, 2026-10-29.)
- **A retired key's line keeps its text** in the table `mg tlk-alloc`
  writes (a key taken out of the names file): a number saved in a
  character or an item still shows what it said, not an empty line, and
  the line stays the key's for when it is named again. Said in the
  manual's Strings by name. (Settled by the owner, 2026-10-29.)
- **A talk table's JSON is one table's** (`mg tlk-export`, the talk
  table editor's Export JSON), as `nwn_tlk`'s is and a nasher repository
  keeps it: the feminine table is a file of its own there, exported on
  its own (`mg tlk-export TABLEf.tlk`); the CSV carries both. (Settled
  by the owner, 2026-10-29.)
- **Marker models unlit:** stores, sounds and waypoints use the game's
  marker models in their materials' colors, unlit, so that their colors
  tell apart in a dark area. Aurora lights them as any model (captured
  2026-10-29 in the probe made always dark: a waypoint's and a store's
  yellow arrow from 243, 216, 0 by day to 76, 100, 0); Moonglow keeps
  its own by the owner's decision. (Settled by the owner, 2026-10-29.)
- **Alt for the camera and the selection:** Alt + right drag turns the
  selection and Alt + middle drag moves the camera; on a desktop that
  takes Alt + drag, the camera moves by Ctrl + drag and the selection is
  raised by Shift + drag of its blue arrow and turned by its ring or Q
  and E. Aurora turns the selection with Shift + right drag, which turns
  the camera in Moonglow (the handles shown), and there is no key for
  the camera's focus (Alt + middle click): Moonglow keeps its own design
  by the owner's decision. (from builders' reports after 1.10.1)
  (Settled by the owner, 2026-10-29.)
- **Tile Properties' Defaults** sets the lighting scheme's first colors
  and every loop. Aurora's, compared on Interior Evil (2026-10-29,
  `captures/wave1/tile-defaults.mod`), changed nothing shown; Moonglow
  keeps its own by the owner's decision. (from the research notes)
  (Settled by the owner, 2026-10-29.)
- **Exact tile's reach** (issue #29): the Gallery offers a terrain's and
  a crosser's tiles, not a group's pieces (one goes in alone through
  Tile Properties' All tiles); an exact tile takes the replaced tile's
  height; a corner it disagrees on with a neighbor is read as the tile
  to the north or east has it (`Lattice::from_tiles`). The client draws
  such a seam as the area view does (`reading_exact_tile_seams`,
  2026-10-29); the Gallery's reach and the corner rule are Moonglow's
  own design. (Settled by the owner, 2026-10-29.)
- **Tile Height and what stands on a tile** (issue #29): Raise/Lower's
  corner strokes move no object, and the control's ±1024 is Moonglow's
  reading bound, not the engine's; an object over a tile's square goes
  up or down with it, as the server and the client put it
  (`a_tile_s_own_height_stands_where_the_engine_puts_it`,
  `reading_tile_heights`, 2026-10-29). (Settled by the owner,
  2026-10-29.) Flatten Tiles and Shift Height's Keep connections are the
  exception: what stands on a tile they change moves by the change of the
  ground under it (ruling OB-1 C, 2026-12-09, [the
  proposal](tile-heights-proposal.md)); Raise/Lower still moves none.
- **Escape during a drag** drops it (the drag's other tools, brushes and
  pastes, drop on Escape too). Aurora's ignores it: Escape pressed before
  the button is let go changes nothing, and the object is put down where
  it was dragged (captured 2026-10-29, `captures/wave1/esc-drag.mod`);
  Moonglow keeps its own by the owner's decision. (Settled by the owner,
  2026-10-29.)
- **What a module's tabs don't open again, by design:** a hak never
  saved and a 2DA in one, and a 2DA's Edit a Copy not saved yet (no
  file to open again); a camera moved since the tabs were last written,
  after a crash (they are written when they change, a window is moved,
  the module closes or Moonglow quits, not as the camera moves); a
  placed object moved outside Moonglow with another of its tag and
  blueprint added (neither is taken for it); a kept Options tab making
  its draft as Tools › Options does, which looks for the game's install
  (Steam's library files) as the module opens. (a builder's report,
  October 2026) (Settled by the owner, 2026-10-29.)
- **The round trip** (`mg roundtrip`, Build › Round-Trip Check) compares
  a GFF written anew by its fields, not its bytes: Moonglow lays a GFF
  out its own way, as every edit does. It doesn't ask the game or Aurora
  (the engine and Aurora tests do, on the game's own modules), and the
  formats it doesn't write anew (scripts, models) are held to their
  bytes by the saved copy. (Settled by the owner, 2026-10-29.)
- **Described variables (C2): an object's or a location's value is not
  described** (The Domains of Dread's builder proposal): what a file
  holds of one is an object's id or a place in an area, which no list,
  range or default describes; `values`, `min`, `max` and `default` are
  refused for them, said by line. (Settled by the owner, 2026-10-29.)
- **Reset Factions to Parent Factions in Export** starts unticked.
  Aurora's starts ticked (`xbFactionReset`, the parity inventory and the
  capture of Aurora's Export, 2026-10-29); Moonglow keeps its own by the
  owner's decision. (Settled by the owner, 2026-10-29.)
- **The start location has no Shift axis arrows:** they stay the
  objects'; the marker lies on the ground, where the game puts a player,
  and its drag and Adjust Location place it exactly: left out by the
  owner's decision. (Settled by the owner, 2026-10-29.)
- **Variable sets** hold int, float and string variables only, as the
  Variables window edits: object and location variables mean nothing
  outside their module. A set's Undo Delete lasts while the Variable
  Sets window is open and a rename is put back by renaming it (neither
  is in Edit › Undo, the module's), and `variable-sets` has no folders
  inside it. (Settled by the owner, 2026-10-29: the triage's proposals.)
- **Tile Properties on several tiles** writes only the control changed
  into every tile chosen: since Tile Properties became the Right Dock's
  panel (M4's U5) there is no OK, and "set" means changed in the panel,
  each change written at once as its own step (a control chosen, even
  to the value the first tile shows, goes to every tile that has it; a
  control not touched writes nothing). Aurora's OK writes every value
  shown, the first tile's, into all of them, and the source lights and
  loops it shows disabled as 0 (captured 2026-10-30,
  `captures/wave2/tiles-one.mod`: Main Light 1 changed alone on two
  tiles of lights 5, 6, 1, 2 and 10, 11, 3, 4 left both 27, 6, 0, 0,
  their loops 0); Moonglow keeps its own, as the owner's report on Tile
  Properties asked. (Settled by the owner, 2026-10-30; restated by M4's
  U5, 2026-11-15.)
- **The game's text in the language edited, and the feminine talk
  table:** the install is read as that language when its
  `lang/<code>/data/dialog.tlk` is there (its talk table, and the rest
  of its `lang` folder); a module's custom talk table is one file
  whatever the language (`the_install_s_language_is_the_one_edited`).
  The feminine table is not shown: Aurora shows a line by
  its StrRef from the masculine table alone (a custom table's line 1 in
  its conversation editor, an item named by line 0 in its palette:
  "W2 MASCULINE", with `w2f.tlk` beside it saying "W2 FEMININE",
  2026-10-30), as Moonglow does: the feminine table is the game's for a
  woman's character. (Settled in Aurora.)
- **`mg` builds the GPU stack by default** for `mg nui render` (drawn
  with wgpu) and `mg nui layout` (a frame of the NUI Creator's canvas,
  egui, no GPU), both of mg-ui: 229 crates, 2 min 42 s cold (`cargo
  build --release -p mg`, 4 jobs), 37.8 MB. Without the feature
  `nui-preview` (`--no-default-features`) `mg` is 140 crates, 87 s and
  22.7 MB, and has neither command (clap says "unrecognized
  subcommand"). The packages keep the default, so only builds of `mg`
  from source would gain from the canvas in a crate of its own, with
  egui and no wgpu, which was looked into on 2026-10-29 (the deferred
  sprint's package m11) and is several days: the crate would take
  `nui_view/preview/` (the canvas, about 3,400 lines), `skin.rs`
  (1,400), the painting half of `draw.rs`, `layouts.rs`'s variant in its
  window and `interaction.rs`'s session, and the 25 or so fields of
  `nui_view::State` the canvas reads; and what the canvas reaches into
  the editor for would become hooks (`design::node_name` and `Insert`,
  `structure::select`, `drag_target` and `Drag`, `widgets::field_label`,
  `widgets::dropdown` and `fields::hinted`). Kept as it is while no one
  builds `mg` alone. (Settled by the owner, 2026-10-30.)
- **`mg merge-gff`: an object both moved and retagged on one side** is
  taken as removed and another added (a conflict where the other side
  changed it): matched by its blueprint alone, an object one side
  removed while it placed another of the blueprint elsewhere would take
  the other side's change (the merge review's ruling, 2026-10-30; the
  chest A / chest B test). (Settled by the owner, 2026-10-30.)
- **A module's files changed outside, read on a thread of their own**
  (`mg_module::outside`; their reads' allocator arena is settled above):
  a reload that touches resources the undo history has changes to
  clears the whole history (undoing an earlier change to them could not
  be done from what they are now; a command's other edits are not taken
  apart from it); a script open in the editor with typing not yet
  applied counts as changed here (it is unsaved work, and the window
  asks which to keep); the haks and the `override`, `development` and
  portrait folders (and the custom talk table) are read again on the
  window's thread after a change, measured on an `override` of 20,000
  files at 20 ms each time something in it changes (the look that finds
  the change 7 ms; the machine's load 2.2 on 32 CPUs): three frames at
  144 a second, once a change. The three kept as they are. (Settled by
  the owner, 2026-10-30.)
- **An inventory's item made from the blueprint, between a placed object
  and a blueprint:** an item carried (dragged, pasted) between them is
  made from its blueprint where it lands, keeping its flags, as a
  blueprint's inventory holds only a blueprint's name. (a second
  builder's review, October 2026) (Settled by the owner, 2026-10-30.)
- **An inventory's moved row keeps its grid place:** a row dragged
  within a list takes its place in the list, and keeps its `Repos_PosX`
  and `Repos_Posy` (where the game's inventory grid shows it), as
  Moonglow shows a list, not Aurora's grid. (a second builder's review,
  October 2026) (Settled by the owner, 2026-10-30.)
- **A Polish name in the English text, with another editing language:**
  String Edit reads and writes the Windows-1252 languages' text as
  Windows-1250 when Polish is the editing language (`text.rs`'s
  `entry_codepage`); with another editing language a Polish name kept
  in the English text is read as Windows-1252, as an English game and
  Aurora (the system's codepage) show it: Moonglow has nothing else to
  know the text's codepage by. (issue 13's other half, from builders'
  reports after 1.19.1) (Settled by the owner, 2026-10-30.)
- **What the Module Uses, a script's strings and the release cut**
  (`--usage`, `mg_preview::usage`): a script's string counts as a use of
  whatever it spells, whatever the string is for (a release cut keeps
  too much rather than too little; said in the manual), and a per-hak
  list for the release cut (a folder of the used assets to pack smaller
  haks) is not written: `--json` has the lists, and writing haks from
  them goes beyond what was asked. (Settled by the owner, 2026-10-30.)
- **Custom lights' rows and models no light uses any more** stay in the
  hak (Custom Light…, `mg_module::lights`), as a row's number is what
  placed lights know it by. (from builders' reports after 1.16.2)
  (Settled by the owner, 2026-10-30.)
- **A tile's emitters' keys:** a tile's emitters take their keys from
  the animations playing on it as one animation as long as the longest
  (`scene.rs`); the game's tiles' keys are constant, and one that
  changed over a shorter loop would run slow, but no tile of the game's
  has such keys. (from builders' reports after 1.14.1) (Settled by the
  owner, 2026-10-30.)
- **Grass to the end of the view:** the client's Grass Far Render
  Distance (`graphics.grass.render-distance`, 900 by default and at the
  least, to 30,000) is in square meters, the grass fading out over the
  last fifth or so of its root from the eye: at 900 the white tufts are
  whole to about 22 m and gone by 28 to 30 m (`reading_grass_placement`
  with `MG_GRASS_DISTANCE`, 2026-10-29), at 3,600 they reach the horizon
  of the 4 by 4 area. Moonglow's go on, whole, to the end of the view,
  as the owner asked of an editor's camera on 2026-10-23 (grass seen
  only about its target was what he took for a fault; from an editor's
  height, 30 m from the eye is no grass at all): not cut at the
  client's distance. (Settled by the owner, 2026-10-30.)
- **`mg pack` compiles models only when asked** (and a nasher project's
  Pack, by its project file's `[pack] compile_models`; the compiler and
  writers in `mg-mdl`, moved from the viewer's `crates/mgv-mdl` at its
  0.1.6): the game reads text and a pack's bytes should not change
  unasked, so it stays off by default. (Settled by the owner,
  2026-10-30.)
- **A module's `encoding.2da`, the four kept by choice** (EE 1.87: a
  table of the Unicode character each byte of the game's text stands
  for; the toolset, plugins and `mg` read and write a module's text by
  it wherever they are given the module, as the server reads it,
  `engine_encoding.rs`): a prefab's file keeps the bytes (written as
  Windows-1252 text, so that it is the same object in any module); a
  hak's description is the hak's, not the module's; a nasher project's
  sources are converted by its `nasher.cfg`'s `--nwn-encoding`, as
  nasher's own tools convert them, so that the bytes nasher packs are
  the module's; and the toolset reads the game's text by Options ›
  Language, not by the user folder's `game.language.codepage`, which
  the server honors and `mg lsp` reads. An exported or imported
  conversation is spelled over as a whole, its punctuation too (of no
  matter unless a table moves ASCII's own characters). (a builder who
  knows the engine, after 1.19.1) (Settled by the owner, 2026-10-30.)
- **Where the NUI preview is known to differ from the game** (stated in
  [the manual](manual/18-nui-creator.md);
  `crates/mg-ui/src/nui_view/preview.rs`; `mg nui render` and `layout`
  show the canvas): an encouraged control shows its hover look and does
  not pulse (the pulse's period not measured): a still preview shows
  the pulse's peak; and `mg nui layout`'s `overlaps` come of the
  canvas's own layout, which places neighbors apart, so it finds none
  but where the game would lay the window out otherwise, which it can't
  know: said in the manual's command line chapter, as it is. (the
  review of the NUI Creator's pull request, October 2026) (Settled by
  the owner, 2026-10-30.)
- **F6 against a builder's own binding:** a command a builder already
  gave F6 to is in conflict with Next Pane; Options › Keyboard lists
  the conflict, and the pane's wins until one of them is changed: the
  builder's binding is theirs to change. (Settled by the owner,
  2026-10-30.)
- **JPEG and BMP pictures of a NUI window are read with the `image`
  crate:** nothing else in Moonglow reads them, and the client takes
  them for a NUI picture alone (JPG first, BMP after PNG); the NUI preview's
  pictures (`skin::Assets`) and the UI's (`images::Loader`) keep their
  own orders on purpose, and both read a picture the module changes
  again at once (since 2026-11-25). (By design.)
- **Advanced Search: conversations edited together** (the last of
  "Advanced Search, what it doesn't do", from builders' asks on Discord,
  October 2026; closed 2026-11-25). Its other parts are built: a field
  set is added where it is missing with **Add where missing** checked
  (off by default, since the engine reads a missing field as its
  default; only where the object's kind has the field in the game's
  files, `mg_schema`, of the type given there); objects of one kind
  found in several areas open in one Edit Together, one undo step
  across the areas; and the items placed objects hold or stores sell
  open together as well. Conversations still open one at a time, by
  design: a conversation is one tree in its own editor, with no form of
  fields that several could share, and what a builder changes on many
  (a line's script or a field found on it) Change the N checked
  already sets on each line found, in one step. An item inside a bag
  held is not among the held items edited together, also by design:
  Properties open on the items a placed object holds itself, the bag
  among them. (By design.)
- **NWNT and a typed line break: refused** (the owner's word,
  2026-11-25): a nasher NWNT project refuses to save a file whose text
  holds a typed `\n` or `\r` (`C:\new`) and names the field, as it
  refuses a label with a dot, since NWNT would read it back as a line
  break. Saving it with a note in the log was the other choice; a file
  that comes back changed was not wanted. Labels with `[`, `]` or a
  trailing space are kept (Moonglow's reader reads them back). (the
  review of November 2026, F5)
- **A resource name past ASCII in a module folder: the rule kept**
  (the owner's word, 2026-11-25): a byte above 0x7F goes through a
  folder as the character of its number and is read back as that byte,
  so file names are the same on every system and valid in a
  repository. A loose file another tool named in UTF-8
  (`pièce01.utc`) is read as byte 0xE8, not as the game on Linux reads
  it from `override/`; such files are rare. (the review of November
  2026, F7)
- **Bulk saves are not flushed file by file** (the owner's word,
  2026-11-25): a module folder's save, a project's save and NWSync's
  data files are written to a temporary name and renamed
  (`write_replacing_one_of_many`), without a flush. A flush costs about
  1 ms a file (3,000 files 0.07 s without, 2.95 s with); the rename
  already leaves the old file or the new one, and only a power cut
  during the save is at risk. (the review of November 2026, P17)
- **Verify's hak cache and a hak rebuilt alike: kept** (the owner's
  word, 2026-11-25): what Verify keeps of a hak is named by its folder,
  its entries, its name, time and size; a hak rebuilt with the same
  time, size and layout, only its data changed, is taken for the old
  one. A rebuild changes the time, and hashing every hak's data on every
  run was not wanted. (the review of November 2026, V14)
- **A talk-table import far past the end: no limit** (the owner's word,
  2026-11-25): an import that reaches a row far past the table's end is
  one undo step, with no bound on the gap; a team's range may begin
  high, and one undo removes the empty rows. (the review of November
  2026, P4)
- **The model viewer's ground shadow: a shadow map always** (the
  owner's word, 2026-11-25): drawn as a shadow map whatever Options'
  Shadows quality says (`shadow_volumes = false` before its draw),
  since stencil volumes cast no skins and a creature's body would cast
  no shadow in the viewer. (the review of November 2026, the renderer's
  page)
