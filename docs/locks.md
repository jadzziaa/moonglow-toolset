---
type: Reference
title: The machine's locks - quiet, the off-screen display and the GPU
description: The protocol every program shares to keep the machine quiet for a timing run, to take turns at the off-screen display (the game client, Aurora, the display's restarts) and at the GPU devices that tests open - the lock files, their modes, the order, MOONGLOW_LOCKS_HELD, the holder line, the waits and messages, who takes what and what takes nothing - for an outside program that wants to honor it.
tags: [locks, flock, quiet, display, gpu, tests, oracle, protocol]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T21:07:02Z }
sources:
  - id: code
    resource: "crates/mg-lock/src/{common,display,file,order,places,quiet,slots}.rs, apps/mg/src/lock.rs, crates/mg-testkit/src/{lib,joined,quiet_tests}.rs, crates/mg-testkit-gpu/src/gpu.rs, tools/locks.sh, tools/aurora/{headless,run-aurora}.sh, tools/nwclient/run-{client,server-and-client}.sh, tools/dx12/{dxc,fxc}.sh"
    title: The implementation
  - id: owner-order
    resource: human:august (2026-12-02)
    title: The order with TDoD's locks (TDoD confirmed), mg lock and its file form, the slot wait
  - id: owner
    resource: human:august (2026-11-25)
    title: The owner's ruling that the two kinds of lock be built
  - id: owner-quiet
    resource: human:august (2026-11-27)
    title: The owner's approval of the quiet hold, a third kind
---

# The machine's locks: quiet, the off-screen display and the GPU

Three kinds of lock, all `flock(2)` advisory locks on files (Rust's
`std::fs::File::lock` is the same family; `flock(1)` interlocks with it).
Another program that needs the machine to itself, uses the off-screen
display, or runs Moonglow's test suites, takes turns with Moonglow by taking
the same files the same way.

## The quiet lock

A run that measures time (a frame-timing run, Moonglow Client's soak) needs
the machine to itself: a test suite beside it moves its numbers. It holds
the quiet lock **alone**. The ordinary heavy runs (test binaries, the
oracle scripts, an orchestrator's suites) **share** it: they never exclude
each other, and they all exclude a quiet run, waiting while one holds it.

| | |
| --- | --- |
| Files | `${XDG_STATE_HOME:-$HOME/.local/state}/moonglow/locks/quiet.lock` and `quiet.gate`, beside the GPU slots (not moved by `MOONGLOW_ORACLE`: the machine is the machine) |
| An ordinary run | `quiet.gate` shared, then `quiet.lock` shared, then the gate given back; the lock kept for the run's life |
| A quiet run | `quiet.gate` exclusive, then `quiet.lock` exclusive, both kept for the run's life |
| Made | on first use, never deleted |
| Holder line | the quiet run writes one line into `quiet.lock`, as the display's holder does: `PID 1234, started 09:12:05, <command>, in <cwd>` (ordinary runs write nothing: there are many) |

**The gate** puts a waiting quiet run first. A lock waiting to be exclusive
does not stop new shared takers, so test binaries starting one after another
could keep a quiet run waiting for ever. A quiet run takes the gate before
it waits for the ordinary runs already running: new ones stop at the gate,
and the quiet run starts once those end. An ordinary run is at the gate only
for the moment it takes the lock.

### Waiting and refusing

* Both kinds wait up to `MOONGLOW_LOCK_WAIT` seconds (default 1800; `0` refuses at once), saying so on **stderr** at once and every 5 minutes. With `0`, an ordinary run is refused at once at the gate; past the gate it still waits a moment, up to 5 s, for a quiet run that is just ending (it has given back the gate and not yet the lock).
* The PIDs a line names come from `/proc/locks` on Linux, which names a file by its inode and by the file system's device. `stat` does not always give that device: btrfs gives a subvolume's own (on the development machine's `/home`, `stat` says 0:55 and `/proc/locks` 0:35 for the same file). So the inode picks the candidates, and a PID counts only where it has a descriptor of its own on the file (`/proc/PID/fd`). Only the words come of it, never who gets the lock.
* An ordinary run: `waiting for a quiet run to end: held by <holder line>; up to 30 min` (the holder line only while the run it names holds the gate; else the gate's holders' PIDs, or `someone`); past the wait, `the machine is still kept quiet after 30 min: nothing was run`.
* A quiet run: `waiting for the machine to be quiet (2 runs hold it: PIDs 1234, 5678); up to 30 min` (PIDs from `/proc/locks` on Linux, else `other runs hold it`), or the ordinary run's line while another quiet run holds it; past the wait, `the machine is still busy after 30 min: nothing was run`.
* A script refuses with exit status 2; a test panics with the refusal.

### Held by an ancestor

A holder of either kind exports `MOONGLOW_LOCKS_HELD=quiet` (in its comma
list) to what it starts, and anything that sees `quiet` there shares
nothing again. A holder **alone** exports `quiet-alone` as well as `quiet`,
and a `hold quiet` (`tools/locks.sh`, `mg_testkit::quiet::hold()`) that sees
both takes nothing. Where it sees `quiet` without `quiet-alone` it refuses
(status 2; a panic in Rust) and says to put `hold quiet` outside: an ancestor
shares the lock, and a timing started in there would run with the machine
shared and nobody told (`hold display` shares the quiet lock, so
`hold display -- ... hold quiet -- ...` did just that). A program of yours that holds the lock alone
but exports plain `quiet` is refused too, loudly: give it `quiet-alone`. This matters more than for the display: a child that shared the
lock again would wait at the gate behind a quiet run that is waiting for
the child's own parent. A Rust holder passes it in the `Command`'s
environment (`mg_testkit::quiet::held_by_us`; `display::held_by_us`
passes `quiet` and `display`; both pass `quiet-alone` where the process
holds it alone).

### How a test run honors it

`cargo test` itself takes nothing. Each test binary shares the quiet lock
for the rest of its run at the first of these, before anything else is
taken:

* its first GPU hold (`mg_testkit::gpu::hold`, `open`, `alone`), before the GPU slot;
* its first display hold (`mg_testkit::display::hold`), before the display;
* its first `mg_testkit::nwn_root()`, which every corpus test calls (`corpus!`).

So a whole suite waits, binary by binary, while a quiet run holds the
machine, and a quiet run waits for the binaries already running to end.
Tests that touch none of these (the plain unit tests) take nothing: they
are light. A binary that waits mid-run does nothing in the meantime.

A timing run holds the machine around the whole command:
`tools/locks.sh hold quiet -- cargo test --release -p mg-ui --test frame_perf -- --ignored`
(its binary sees `quiet` and `quiet-alone` in `MOONGLOW_LOCKS_HELD` and shares nothing). A
Rust program holds it for its own life with `mg_testkit::quiet::hold()`,
called before any GPU or display hold.

## The display lock

One exclusive lock covers the off-screen display, Aurora and the game
client. Input sent with `xdrive.py` goes to whatever window has focus and a
client's window is found by its title, so every run on the display needs it
alone; restarting the display kills whatever else is on it. There is no
shared mode.

| | |
| --- | --- |
| File | `${MOONGLOW_ORACLE:-$HOME/.local/share/moonglow-oracle}/locks/display.lock` |
| Mode | exclusive, held for the run's life |
| Made | on first use, never deleted (deleting a lock file splits it into two locks) |
| Holder line | the holder writes one line into the file: `PID 1234, started 09:12:05, <command>, in <cwd>` (on Windows a lock is mandatory, so the line can't be read while the file is held: a waiter says "held by someone"; the display is Linux's alone) |

Take it **before** restarting the display (`headless.sh stop`, `start`) and
before `headless.sh check`, and keep the descriptor open for as long as
anything is on the display. A session that is started must not inherit the
descriptor (the headless KWin would hold the lock for its life): close
every descriptor above 2 in the process that launches it
(`mg_close_extra_fds` in `tools/locks.sh`).

### Waiting and refusing

* Wait up to `MOONGLOW_LOCK_WAIT` seconds (default 1800; `0` refuses at once).
* While waiting, on **stderr**: `waiting for the off-screen display: held by <holder line>; up to 30 min`, repeated every 5 minutes. A line left by a holder that has ended is not shown: the waiter says the PIDs that hold the file, or `someone`.
* Past the wait: `the off-screen display is still held after 30 min: nothing was run`, exit status 2. (A wait under a minute set by hand says seconds; `0` says `0 min`.)

### Held by an ancestor

A lock belongs to the open file, so a child that opens the file its parent
holds would wait for its own parent. A holder exports
`MOONGLOW_LOCKS_HELD=display` (a comma list); anything that sees `display`
in it takes nothing.

## GPU slots

Tests that open a GPU device (`mg_testkit::gpu::hold`, `open`, `alone`) take
one slot of the machine, so that test binaries run at once keep at most N
devices open between them (a run of dozens at once once coincided with a
kernel panic).

| | |
| --- | --- |
| Files | `${XDG_STATE_HOME:-$HOME/.local/state}/moonglow/locks/gpu/0` to `N-1` (not moved by `MOONGLOW_ORACLE`) |
| N | `MG_TEST_GPUS`, default 4: a process uses slots `0` to `N-1` |
| Mode | exclusive, one slot per test, held until the test ends (`release()` earlier) |
| Taking | `try_lock` each slot in turn; while all are held, poll every 50 ms (a lock cannot wait for "any of N") |
| Waiting line | after 10 s, then once a minute, on stderr: `waiting for a GPU slot (4 held: PIDs 1234, 5678)` (PIDs as the quiet lock's lines find them, else omitted) |
| Wait | up to `MOONGLOW_LOCK_WAIT` seconds (default 1800; `0` refuses at once), then the test panics: `all GPU slots are still held after 30 min (4 held: PIDs 1234): nothing was run`. A process's own tests wait for its places first, so a slot's wait is always for other processes |

The slot is unlocked explicitly before the file is closed: a child spawned
on another thread can hold a copy of the descriptor until its `exec`. Where
the folder cannot be made (no home, a read-only disk), the hold says so once
and goes on with the process's own places: a test never fails for want of a
slot. `alone()` is alone in its process (it is about process-wide render
state): it takes all the process's places and one slot.

**A child under a test's slot.** `gpu::hold()` gives a guard, `Hold`,
whose `tell(&mut command)` adds `gpu` (and the quiet lock the process
shares) to that one command's `MOONGLOW_LOCKS_HELD`, each once, setting
nothing process-wide: a child another thread starts meanwhile is told
nothing. A process told `gpu` takes no slot of the machine and has one
place (`places()` is 1): it shares its parent's slot; it opens one more
device, and a grandchild a told child tells in turn one more again. Only for a child
the holder waits on: the hold must outlive the child (Moonglow Viewer's
`mgv --lock` runs under a test this way).

**A slot for a command.** `mg lock hold gpu` shares quiet first and takes
one of the same slots. A nested hold borrows it. The marker is `gpu`
without an `-alone` suffix. Run GPU work serially inside the command,
since sibling processes would all borrow that slot. On Unix the slot
descriptor survives exec. On Windows the waiting parent keeps it.
Forcing that parent to exit frees the slot even if its child is still
running.
An unusable slot folder or a timeout stops the command with status 2.
There is no `share gpu`.

## The order

**The quiet lock, then the display, then a GPU slot.** Nobody upgrades a
lock: a process that shares the quiet lock never takes it alone
(`mg_testkit::quiet::hold()` panics, naming the rule, after anything that
shared it), since two runs doing so would each wait for the other's share.
A timing run's `hold quiet` goes outside everything else that takes a lock,
a `hold display` included; inside one it is refused
([Held by an ancestor](#held-by-an-ancestor)).
Taking the display shares the quiet lock first (`mg_lock_display` in
`tools/locks.sh`, `mg_testkit::display::hold`), and a test binary's first
GPU hold does too, so the quiet lock always comes first.

Between the display and the GPU: a test that holds a
GPU place and waits for the display could wait for a run that holds the
display and waits for a slot, so `mg_testkit::display::hold()` panics, naming
the rule, when its first call comes from a thread that holds a GPU place.
The client tests call `common::gpu_after_display()` instead of
`gpu::hold()`.

With TDoD's own locks (TDoD's order, which it confirmed), the whole order
is **quiet, display, rules, plugin, library, gpu** (`mg_lock::order`).
TDoD takes no GPU slot. Every taker refuses a lock where
`MOONGLOW_LOCKS_HELD` names a later one ("display comes before library
... take display outside it"), status 2: `mg lock` (the quiet lock it
shares first too), `locks.sh`'s display and quiet takes, and
`mg_testkit::display::hold` in a test, which refuses at once. Each
refuses a hold where an ancestor only shares the lock: nobody upgrades.
The display and each GPU slot are exclusive, named `display` and `gpu`.

## Any lock file, and `mg lock`

`mg lock` runs a command holding a lock, as `tools/locks.sh` does, with
the same files, waits, words, status 2 on refusal and
`MOONGLOW_LOCKS_HELD`:

```sh
mg lock hold quiet -- CMD...      # the machine alone (a timing run)
mg lock share quiet -- CMD...     # an ordinary heavy run
mg lock hold display -- CMD...    # the off-screen display (shares quiet first)
mg lock hold gpu -- CMD...        # one GPU slot (shares quiet first)
mg lock share --file PATH --name library -- CMD...   # any lock file, by its name
mg lock hold --file PATH --name NAME --after plugin -- CMD...
```

* **The file form.** `--name` gives the file's place in the order:
  `rules`, `plugin` or `library` take their own. A name of its own needs
  `--after RANK` (it goes just after that one), or `mg lock` refuses. The
  path never decides the place. A file lock shares the quiet lock first.
  Its holder exports the name (and `NAME-alone` for a hold), and a
  command under it that asks for the same lock takes nothing. A name of
  its own is exported with its place, `NAME@RANK` (`ours@45` after
  plugin; the order's are 10 apart), so a child under it keeps to the
  order too, and the same name asked for at another place is refused.
  The order's own names are exported as they are (`quiet`, `display`,
  `rules`...), so every reader that looks for `,display,` or `,quiet,`
  in the list reads them as before.
* **Another program's file is its owner's.** It is opened to read (all
  `flock` needs): nothing is written into it, and it is not made where it
  is missing. `--holder-line` writes the holder's line into a file of
  your own (made if missing), with `hold`.
* **The wait.** `--wait SECONDS` stands for `MOONGLOW_LOCK_WAIT`. A
  waiting line names the holders, found from `/proc/locks`: `waiting for
  library (PATH): held by PIDs 1234, 5678; up to 30 min`. Past the wait:
  `library (PATH) is still held after 30 min: nothing was run`, status 2.
* **The descriptors.** On Unix, `mg lock` clears the locks' close-on-exec
  flag and becomes the command (exec), so the locks last as long as the
  command and what inherits them, as with `locks.sh`'s `exec "$@"`. The
  command's status is `mg lock`'s (127 where it is not found). On Windows
  it starts the command and waits for it: the locks end with `mg`.
* **What a lock is inherited by.** Every lock descriptor is inherited by
  what the command starts. Anything long-lived started under a hold (a
  session, a daemon) closes the descriptors above 2 first, as
  `headless.sh` does for its session (`mg_close_extra_fds`), or it keeps
  the lock for its own life. Rust holders keep their files close-on-exec
  and tell children by `MOONGLOW_LOCKS_HELD` alone.

TDoD's tools take their own share of the library beside a parent's share
and refuse to write under one, so a run under `mg lock share --file ...
--name library` needs nothing from them.

## Who takes what

| Taker | Takes |
| --- | --- |
| A timing run, Moonglow Client's soak | the quiet lock alone, for its life (`tools/locks.sh hold quiet -- CMD...`, `mg_testkit::quiet::hold()`, or the example below) |
| An orchestrator's suites, any other heavy run by hand | the quiet lock shared (`tools/locks.sh share quiet -- CMD...`); test binaries share it themselves |
| Test binaries (`mg_testkit`'s first GPU or display hold, `nwn_root`) | the quiet lock shared, for the binary's run |
| `tools/aurora/headless.sh start` (only when it launches a session), `stop` | the quiet lock shared and the display, for the command |
| `tools/aurora/run-aurora.sh run` | the quiet lock shared and the display, for Aurora's life (Wine inherits the descriptor; it ends a few seconds after Aurora closes, or at `run-aurora.sh kill`) |
| `tools/aurora/run-aurora.sh kill` | nothing to wait for: it ends Aurora's Wine under an ancestor's hold, under Aurora's own (the holder line is `run`'s) or a free lock (held for the kill), and refuses at once, status 2, under another run's. It does not wait, because Wine holds the lock `run` took: a kill that waited would wait for the Aurora it is to end |
| `tools/dx12/dxc.sh`, `fxc.sh` | nothing: they run in their own Wine prefix (`${MOONGLOW_ORACLE}/wineprefix-dx12`), so `run-aurora.sh kill` doesn't end them and they never keep Aurora's locks |
| `tools/aurora/headless.sh check` | nothing. It refuses `:0` and anything not `:N`, a display not the running session's, a session whose `session.id` (PID, start time, boot id; `session.pid` keeps its one PID) names another process, and a display whose Xwayland does not descend from the session (found after `xdpyinfo` opens it: `check` needs `xdpyinfo`, and says so where it is missing). The desktop's `:1` is told apart by that |
| `mg lock` | what it is asked for, for its command's life |
| `tools/nwclient/run-client.sh`, `run-server-and-client.sh` (not with `MG_CLIENT=none`) | the quiet lock shared and the display, for the client's life (a `kill -9` of the sandbox frees it) |
| Client tests in `mg-corpus-tests` (`common::client_lock`, `mg_testkit::joined::start`) | The display once per test binary, kept to the end. A batch reads `DISPLAY` once. A [replay](#replaying-a-client-comparison) can draw without the display. |
| `mg_testkit::gpu` users (mg-render, mg-ui, mg-preview, the corpus tests, the viewer's tests) | one GPU slot per test |
| A person or agent at the shell | `tools/locks.sh hold display -- CMD...` (which shares the quiet lock too) for anything driven by hand: one client run with xdrive calls under it, a whole Aurora capture session |

**Take the lock first, then the display.** Start or check the display
(`tools/aurora/headless.sh start` or `check`) inside your hold, and never
read `DISPLAY` or the display's number before it: the holder before you
may restart the display, so a number read outside the hold can name a
session that is gone. A batch by hand is one hold around a script that
starts the display and runs everything:
`tools/locks.sh hold display -- bash -c 'export DISPLAY=$(tools/aurora/headless.sh start) && ...'`.

## Replaying a client comparison

For a still picture or a timed sequence in `client_render`, set
`MG_CLIENT_PICTURES` to the earlier run's output directory, above
the folders for the individual scenes. Set `MOONGLOW_TEST_OUTPUT`
to a separate directory. The test empties its output folder when
it starts. It refuses to empty its recording. It still takes a GPU
slot to draw Moonglow's side of a comparison. The replay needs no
display. A test that needs to move the pointer or send keys refuses
this mode.

Keep the scene folder intact. A still has a picture and the log for
that picture. A second angle can have its own pair, such as
`client_near.png` and `client_near.log`. The usual `client.png` goes
with `client.log` or, on an older single capture, the game's log
under `user/logs`. When a sequence follows the still, the game's
log belongs to the sequence. Keep it with `client.frames` and
`client_0.png`, `client_1.png` and the rest. The times in
`client.frames` are seconds since the first picture. They include
the time spent taking the pictures.

Some tests also keep named pictures in the oracle folder.
`MG_CLIENT_CAPTURED=1` checks those first. On its own it still
takes the display lock, since a missing picture needs a fresh run.
With both variables set, a miss goes to the recording. Leave
`MG_CLIENT_CAPTURED` unset to use only the recording.

## The display's history

`${MOONGLOW_ORACLE}/locks/display.history` keeps one line per event at the
display, the last 1,000 (`mg_display_history` in `tools/locks.sh`), so a
run that failed can be set beside what happened to the display at the time:

- `headless.sh start` when it launches a session (its display and session PID, or that it did not start), and `headless.sh stop`;
- `run-client.sh` at the client's start (the display, the scratch folder, the arguments) and at its end, with the exit status (a SIGTERM or SIGINT to the script stops the client and still writes the end, which is how the client tests stop it, `common::stop_client`; a `kill -9` of the script leaves no end line: the sandbox dies with it);
- `run-server-and-client.sh` at its start.

Each line gives the UTC time, the PID, the event, the lock's state (held
by this run, held by an ancestor with its holder line, or not held), the
PID and command line that called the script, and the folder:

```
2026-11-25T19:02:11Z PID 41230: run-client.sh end: status 0, /…/target/test-output/client_reading_x; lock held by an ancestor (PID 41190, started 14:01:30, client_render, in /…); called by PID 41190 /…/client_render-… --ignored; in /…
```

Other programs that restart the display through `headless.sh` (TDoD's
scripts do) show in it too.

Taking nothing: the engine runner (`run_server`, `save_game`, `timed_turn`:
`nwserver` is CPU-only), `mg` (but `mg lock`), `mgv`, and the GUIs
(Moonglow, Moonglow Viewer): the owner's window never waits.
`run-server-and-client.sh` with `MG_CLIENT=none` (a server alone) neither
checks a display nor puts one in its sandbox.

## For an outside program

**The quiet lock.** A program that needs the machine to itself (Moonglow
Client's soak) holds it alone, as this shell does around its run (`"$@"`;
bash 3.2 or later, and `flock(1)`, util-linux's on Linux, which macOS
lacks by default):

<!-- example: quiet-alone -->
```sh
#!/usr/bin/env bash
# Holds Moonglow's quiet lock alone around "$@" (docs/locks.md).
locks="${XDG_STATE_HOME:-$HOME/.local/state}/moonglow/locks"
wait="${MOONGLOW_LOCK_WAIT:-1800}"
# (Under a holder alone, nothing to take; under one that shares it, refused.)
case ",${MOONGLOW_LOCKS_HELD:-}," in
  *,quiet-alone,*) exec "$@" ;;
  *,quiet,*) echo "an ancestor shares the quiet lock: nothing was run" >&2; exit 2 ;;
esac
mkdir -p "$locks" || exit 2
exec 8>>"$locks/quiet.gate" 9>>"$locks/quiet.lock"
# (The gate first: new ordinary runs stop there while this waits for the
# runs already going. flock -w 0 refuses at once.)
flock -x -w "$wait" 8 || { echo "another quiet run holds the machine" >&2; exit 2; }
flock -x -w "$wait" 9 || { echo "the machine is still busy: nothing was run" >&2; exit 2; }
echo "PID $$, started $(date +%T), $*, in $PWD" > "$locks/quiet.lock"
export MOONGLOW_LOCKS_HELD="quiet,quiet-alone${MOONGLOW_LOCKS_HELD:+,$MOONGLOW_LOCKS_HELD}"
"$@"   # the run; the locks end when this shell and what inherited 8 and 9 end
```

A program that is an ordinary heavy run (a suite of its own, a batch of
renders) shares it, and so waits while a quiet run holds the machine:

<!-- example: quiet-shared -->
```sh
#!/usr/bin/env bash
# Shares Moonglow's quiet lock around "$@" (docs/locks.md).
locks="${XDG_STATE_HOME:-$HOME/.local/state}/moonglow/locks"
wait="${MOONGLOW_LOCK_WAIT:-1800}"
# (Under a holder of either kind, nothing to take.)
case ",${MOONGLOW_LOCKS_HELD:-}," in *,quiet,*) exec "$@" ;; esac
mkdir -p "$locks" || exit 2
exec 8>>"$locks/quiet.gate" 9>>"$locks/quiet.lock"
flock -s -w "$wait" 8 || { echo "the machine is still kept quiet: nothing was run" >&2; exit 2; }
flock -s -w 5 9 || { echo "the machine is still kept quiet: nothing was run" >&2; exit 2; }
flock -u 8 && exec 8>&-   # through the gate: given back at once
export MOONGLOW_LOCKS_HELD="quiet${MOONGLOW_LOCKS_HELD:+,$MOONGLOW_LOCKS_HELD}"
"$@"
```

The ordinary run takes nothing where `MOONGLOW_LOCKS_HELD` names `quiet`,
the quiet run where it names `quiet-alone`. Take the
quiet lock before the display and before any GPU slot. A program that runs
Moonglow's test binaries needs nothing more: they share it themselves.

**The display.**

1. Share the quiet lock first (the ordinary run above), then open `display.lock` for append (not truncating), `flock -x -w SECONDS`, write your holder line over the file, keep the descriptor open for your run, and export `MOONGLOW_LOCKS_HELD=quiet,display` to what you start. Never `display` alone: a test binary under it must share the quiet lock, which comes before the display, and it refuses ("quiet comes before display").
2. Take it before restarting or checking the display, and read the display's number only inside the hold. Keep your existing checks.
3. Keep the descriptor out of anything that must outlive you.
4. If you run Moonglow's test suites, nothing else is needed: they take the quiet lock, the display and the slots themselves.

**Or `mg lock`.** A program with Moonglow's `mg` on its `PATH` can run
under `mg lock hold quiet|display|gpu -- CMD...`, `mg lock share quiet -- CMD...`,
or the file form. These use the same protocol and files as the shell above.
