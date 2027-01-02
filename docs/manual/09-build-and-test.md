---
type: Manual Page
title: Build, verify and test
description: Build Module, NWSync publishing and haks from a server, Verify Module and its fixes, the Round-Trip Check, Test Module, reloading, and Area Statistics.
tags: [manual, build, verify, test, nwsync]
generated: { by: codex/gpt-6.3-astra, at: 2027-01-02T10:40:45Z }
sources:
  - id: object-identities
    resource: crates/mg-module/src/doctor.rs, crates/mg-module/src/doctor/head_plt.rs
    title: Object UUID and head texture checks
---

# Build, verify and test

## Build Module

Choose **Build › Build Module** to prepare the module for play, as in
Aurora. Select any combination of **Unused**, **Missing Resources**, and **Compile**.
**Spell Check** stays disabled because Moonglow has no dictionary.
Open **Advanced Controls** to select individual checks within each task.

- **Compile**:
  - **Scripts**: also makes debug files if **Generate Debug Information When
    Compiling Scripts** is on (Options › Script Editor).
  - **Creature CR**: recalculates challenge ratings.
  - **Encounters**: updates each creature list with challenge ratings and
    appearances, and removes creatures that no longer exist.
  - **Palettes**: rebuilds the custom palettes, as Aurora's Build and Refresh
    Palette do. They list the module's and haks' blueprints by name (a talk
    table name is kept as its `STRREF`). Entries for override-folder and deleted
    blueprints are removed. A plain save updates only the blueprints you changed
    (see [Blueprints](05-blueprints.md#palettes)).
- **Missing Resources**: scripts, blueprints, conversations, models… that the
  module names but that it, its haks, and the game lack. They are shown in two
  columns by kind (Areas, Creatures, Doors, and others).
- **Unused**: **Scripts**, **Conversations**, and **Blueprints** that nothing
  uses (see [What counts as used](#what-counts-as-used)).

By default, **Compile** and **Missing Resources** are on, **Unused** is
off, and **Advanced Controls** is closed. All items within each task
are on. Your choices apply to all modules. Moonglow saves them as you
make them, even if you cancel or restart. Aurora uses the `[Build Module]`
section of `nwtoolset.ini`. Moonglow uses its own settings.

The buttons are at the bottom of the window.

- **Build**: the main button (Enter).
- **Mark as Used**: for the Unused result chosen in Problems
  ([below](#what-counts-as-used)).
- **Export…**: saves the findings as text, one line each
  (`Error: x.nss: message`).
- **Done**: closes the window (Escape).

The build runs as [long work](#long-work). Then the foot says how many errors
and warnings it found, "in Problems" ([below](#build-modules-results)). **Build
module on save** (Options › General) builds before every save with the window's
defaults, not your check boxes. It thus rebuilds the palettes each time, as
Aurora's Build does.

### Build Module's results

Results appear in **Problems** in the Bottom Dock under a **Build Module**
heading, with counts at the right of the dock's tab bar. Errors come first. Each
row has a severity, a place (a link to the resource, tooltip "Go to it"), and a
message. Hover a cut-off message to read it all.

- Click a row to choose it. Move with the arrow keys, Page Up, Page Down, Home,
  and End.
- Enter or a double-click goes to the resource.
- Right-click a row to choose it and open its menu, or press Shift+F10 on the
  chosen row.
- Ctrl+C copies the chosen finding.

The menu has **Mark as Used** (Unused results only), **Copy** (one line, whole
message), and **Copy All** (every finding under every heading).

During a build the heading says "Build Module is running". With no findings it
says "No problems found", and the log says "No errors found". **Build module on
save** reports the same way. Problems comes to the front, and the Bottom Dock
opens only if the build found something.

If the module changes afterward, the heading says "Changed since the check: not
counted", and the Status Bar's Problems switch no longer counts its findings.
Right-click the heading, or click its **Problems Actions** button (`…`), for
commands on that heading only:

- **Copy These Findings**.
- **Save These Findings As…**: a text file, one finding per line.
- **Remove from Problems** (also Delete, when the heading has the focus).

Closing the module removes its Build Module and Verify findings, so no link can
open another module's resource.

### What counts as used

Advanced Controls chooses which of scripts, conversations, and blueprints
**Unused** lists. A script gets one line, whichever of its files exist:
`Unused: x.nss (source and compiled)`, `x.ncs (compiled only (no source))`, or
`x.nss (source only (not compiled))`. A resource is used if:

- **A field names it**: an event's script, a conversation, a placed object's
  blueprint, an inventory or store item, and so on. The build reads the fields
  as Missing Resources does.
- **A script includes it** (`#include`).
- **A script string spells its name**, in any function, such as
  `ExecuteScript("x")`, `SetEventScript`, `CreateObject`,
  `ActionStartConversation`, or `SetLocalString`. Comments and a script's own
  name do not count. A name quoted inside a longer string does
  (`ExecuteScriptChunk("ExecuteScript(\"x\", OBJECT_SELF);")`).
- **The game runs it from a 2DA** (the module's and haks' 2DAs over the game's):
  - `spells.2da` ImpactScript: spell scripts.
  - `vfx_persistent.2da` ONENTER, ONEXIT, and HEARTBEAT: areas of effect.
  - `statescripts.2da` SCRIPTNAME: charmed, confused, frightened, dominated,
    stunned, and sleeping creatures.
  - `traps.2da` TrapScript: traps set by a script, DM, or player.
  - `disease.2da` End_Incu_Script and 24_Hour_Script.
  - `poison.2da` Script_1 and Script_2.

  The game ignores `areaeffects.2da`, though it names scripts. An override of
  the game's `nw_s0_fireball` counts even without its own 2DA. Your module's own
  2DA also counts if its [description](03-modules.md#a-tables-description) marks
  a column as holding a script (`kind = "script"`), for a table that a script
  reads with `Get2DAString` and runs with `ExecuteScript`.
- **Something the module reaches in its haks or in the game names it**, and
  whatever that names in turn: a placed creature's conversation in a hak, or a
  string that creates a hak's blueprint. Kingmaker keeps conversations and
  blueprints in its hak. Scripts named by the game's spell scripts (Dirge's area
  of effect) count too.
- **The project file names it** in `[used]`.

The build cannot see a name that a script makes at run time
(`ExecuteScript("ai_" + sMode)`, or a name from a variable or one of the
module's own 2DAs). Add it to the project file: choose the Unused result in
Problems and click **Mark as Used** in the Build Module window, or right-click
it and choose **Mark as Used**. The module must be saved where the project file
can go beside it. This writes `[used]` in [the project file](03-modules.md#the-project-file-moonglowtoml) (`NAME.moonglow.toml` beside
a `.mod`, created if needed). The result, and others the entry names, leave
Problems.

After a build with Unused results, **Counted as Used** on the Build Module
heading shows what `[used]` names, each with **Remove**. To add a name or glob
(`j_ai_*`, `*` being any letters), choose the kind, type it, and click **Add**
or press Enter. Globs follow [Verify's leave-out rules](#verify-module). Aurora
never touches the file, so marks survive saving in Aurora. `mg used` does this
from the command line.

Find References says where a script is used, in the same terms. Under the
module's uses it shows **Run by the game, from its 2DAs** (a table's row and
column, from which the module's own table opens) and the `[used]` glob that
counts the script.

## Publish to NWSync

Before players join, their game downloads a server's haks and talk table through
NWSync, from the web server that nwserver names (`-nwsyncurl ADDRESS`). **Build
› Publish to NWSync** writes that server's files into a folder, as
neverwinter.nim's `nwn_nwsync_write` does, with a byte-for-byte identical
manifest.

Choose the **Repository folder** (**Browse…**), then:

- **What goes in:** the module's haks and talk table. The first-listed hak wins
  a duplicate. Script sources, debug files, and area comments are left out.
  Files over 15 MB are refused, as by `nwn_nwsync_write`.
- **With the module itself:** also adds the module's resources, under the haks',
  with a name and description that players see. Use it for single-player modules
  downloaded whole, not for persistent worlds.
- **Group ID:** for servers sharing one repository.
- **Latest:** **Make it the latest (what nwserver serves unless told a hash)**
  points `latest` at the new manifest. nwserver serves `latest` unless given
  `-nwsynchash`.
- **Origins:** **Write an origins file** writes `manifests/HASH.origin` beside
  the manifest (`mg nwsync --write-origins`, as
  `nwn_nwsync_write --write-origins`).
- **Compression:** zstd level 3, as `nwn_nwsync_write`, with the built-in
  reference library (nothing to install).

**The origins file** lists each hak that gave resources, with those resources,
the talk table file, and the module if published. The game ignores it. Moonglow
uses it when your team reads the module's haks from NWSync
([below](#nwsync-content-instead-of-haks)), to know which haks the manifest
holds and write each with exactly its resources for a test.

- It names haks by file name only (`Erf:pw_parts.hak`). `nwn_nwsync_write`
  writes the whole path it was given, so Moonglow keeps your folders off the web
  server.
- Upload sends it with the manifests.
- Republishing with it gives the same manifest (same hash). The next Sync asks
  for it, even if the manifest was kept.

**Compression levels.** `mg nwsync --level` takes 1 (fastest) to 22 (smallest).
The game reads them all. On the game's `potsc_resources.hak` (110 MB), on a
lightly loaded machine:

| Level | Size | Time |
| --- | --- | --- |
| 1 | 52.1 MB | 0.4 s |
| 3 | 47.3 MB | 0.5 s |
| 9 | 45.5 MB | 1.0 s |
| 15 | 44.5 MB | 3.6 s |
| 19 | 42.2 MB | 10 s |
| 22 | 42.2 MB | 18 s |

(`nwn_nwsync_write` at level 3: 47.4 MB in 0.6 s.) Above 19 saves little.

**Publishing.** The foot has **Publish** (main button), **Remove Unused Data**,
and **Upload** (grayed until an upload command is set). × on the title row or
Escape closes the window. `mg nwsync` does the same from the command line.
Publishing is [long work](#long-work) and writes only changed files. **Cancel**
stops before the next file and writes no manifest, so `latest` is unchanged, and
the data already written stays for next time. When done, **Copy** copies the
manifest's hash for `-nwsynchash`. Send the folder to the web server by hand or
with **Upload** ([below](#uploading-to-the-web-server)).

**Keep the server's module loaded when nobody is on it.** Set
`reload-when-empty = false` under `[server]` in `settings.tml` (in Server
Options, turn **Reload Module When Empty** off). Otherwise, the game's server
(89.8193.37) reloads when the last player leaves and offers the module without
its NWSync manifest. The game disconnects a player to download, so a lone player
rejoins, finds the haks missing, and is turned away.

**Remove Unused Data** works like neverwinter.nim's `nwn_nwsync_prune`.
It removes data files over two weeks old that no local manifest references,
emptied folders, and the `.json` files of deleted manifests. The two-week
grace period protects new data from a running or recently canceled publish.

Publishing keeps all manifests, since a server can still specify an older
one with `-nwsynchash`. Delete only manifests you no longer serve
(`manifests/HASH` and `manifests/HASH.json`), then run Remove Unused Data.
The window and log flag missing manifests named by `latest`, missing `.json`
files, and missing data files. Republish the affected module to restore its
data.

**Cancel** stops before the next data file. The window and log show how many
files were removed. Run `mg nwsync-prune` for the same cleanup from the
command line.

### Uploading to the web server

**Upload** sends the folder with your own command, using the tool and login you
already use: an SSH key, a cloud tool's profile, or a saved WinSCP session.
Moonglow stores no password and talks to no server itself. Hosts vary (SSH, an
S3 bucket, a web host's FTP, or a git push to GitLab Pages, as nwn.wiki's free
hosting page lists), and your tools already handle them.

Set the command in **Options › Folders** (**NWSync upload command**), or for a
team in the project's `moonglow.toml`:

```toml
[nwsync]
upload = "rsync -a {part} builder@nwsync.example.org:/srv/nwsync/"
```

It can also be `{ run = "…", windows = "…", unix = "…", input = true }`, like a
[project's command](03-modules.md#the-projects-commands). Your
`.moonglow/user.toml` wins over the team's, and the project's command wins over
the one in Options. The window shows which it uses and where it was set.

**The command runs once for each part of the folder, in order:** `data`,
`manifests`, then `latest`. Each runs only after the one before succeeds (exit
code 0).

- `{part}` is the part's name, and `{folder}` is the folder (quoted if needed).
- It runs in the folder, so `{part}` alone names what to send.
- A failure stops the upload: later parts are not sent, and the log says what
  was sent.
- A part that the folder lacks (no `latest` yet) is skipped.
- If `latest` names a missing manifest, nothing is sent.

Order matters because the server is read during upload: nwserver reads `latest`
at start (unless given `-nwsynchash`), and a joining game fetches its manifest,
then the data. A join fails if a manifest arrives before its data, or `latest`
before its manifest. `nwn_nwsync_write` writes data, manifest, then `latest`.
One command for the whole folder does not keep this order: rsync sends in name
order, so `latest` goes before `manifests/`.

Examples, each with its tool's login:

| Server | Command |
| --- | --- |
| A server that you reach by SSH (rsync sends only what changed) | `rsync -a {part} builder@host:/srv/nwsync/` |
| The same, without rsync (scp sends every file each time) | `scp -r {part} builder@host:/srv/nwsync/` |
| The same from Windows, with a site saved in WinSCP | `winscp.com /command "open mysite" "put {part} /srv/nwsync/" "exit"` |
| An S3 bucket (the AWS command line) | `aws s3 sync {folder} s3://bucket/nwsync --exclude "*" --include "{part}/*" --include "{part}"` |
| A bucket or host that rclone knows | `rclone copy {folder} remote:nwsync --include "/{part}/**" --include "/{part}"` |
| A folder on this computer, or a share (Linux, macOS) | `cp -R {part} /srv/nwsync/` |
| A network share from Windows | `if {part}==latest (copy /Y latest \\server\nwsync\) else (robocopy {part} \\server\nwsync\{part} /E & if errorlevel 8 (exit 1) else (exit 0))` (robocopy's exit codes below 8 mean that it is done) |

rsync, rclone, and `aws s3 sync` send only files the server lacks, so data of a
manifest already there is not resent.

A script of your own gets `MOONGLOW_NWSYNC_FOLDER`, `MOONGLOW_NWSYNC_PART`,
`MOONGLOW_MG` (the `mg` that came with Moonglow), and, in a project,
`MOONGLOW_PROJECT`.

**Upload after publishing and after removing unused data** runs the command
after each, but not after a Cancel or an error. After **Remove Unused Data**, it
sends manifests before data and skips the unchanged `latest`. So a command that
removes from the server what the folder no longer has
(`rsync -a --delete {part} …`) removes a manifest before its data. Otherwise,
pruned files stay on the server until you remove them there.

The upload runs in the background:

- Watch its output under the command name or in the log.
- **Cancel** stops the current command and skips the rest. After a stop or
  failure, the log lists completed parts and where it stopped. Check the server
  before retrying.
- **Show Output** opens **Command Output** (also File › Project › Command
  Output). **Last upload** shows how it ended.
- With `input = true` (in Options, **It reads what I type**), type to the
  command on a line under the output. Moonglow cannot answer a prompt on the
  terminal itself (such as an ssh password): give it a key or an agent.

A command from project files is a program that you did not choose, so Moonglow
[asks about it](03-modules.md#the-projects-commands) before the first run and
whenever its text changes, and keeps your answer in its own settings.

From the command line, `mg nwsync MODULE FOLDER --upload` uploads after
publishing with the project's command, or with yours (`--upload "COMMAND"`).
`mg nwsync-prune FOLDER --upload "COMMAND"` uploads after a prune. In `mg`,
output goes to standard error, and the command reads the terminal, so it can ask
for a password.

## NWSync content instead of haks

You can open a persistent world whose players download its haks through NWSync
without having the hak files: Moonglow reads their content from the same server.
Name it in the project file, `moonglow.toml` in a nasher project or module
folder. For a single-file module, use the file named for it, beside it
(`krezk.moonglow.toml` beside `krezk.mod`).

```toml
[nwsync]
source = "https://nwsync.example.org"   # as nwserver's -nwsyncurl
manifest = "latest"                     # or a manifest's SHA-1, to stay on it
```

The source can also be a **repository folder** on this computer or a shared
drive, with no web server: the folder that Publish to NWSync or `mg nwsync`
writes (`latest`, `manifests/`, `data/sha1/…`). Give it as:

- `source = "file:///srv/nwsync"` (on Windows with a drive,
  `"file:///D:/nwsync"`).
- a whole path (`"/srv/nwsync"`, `"D:\\nwsync"`).
- a path from the project folder, starting `./` or `../` (`"../nwsync"`). For a
  single-file module, it starts from the `.mod`'s folder.

A bare name (`"nwsync"`) is taken as a server name without `https://`, and
Moonglow says so. Sync reads a folder in place and copies the manifest and
missing data into Moonglow's cache, checking each SHA-1 as for a server. The
module then opens from the cache even if the folder is removed, pruned, or
republished. Cleaning up either one never takes what the other holds. The price
is the space for the copy. If the folder is missing, Moonglow uses the manifest
it has, and the log says so.

**Opening a module** adds the server's manifest to the game data as one layer,
where the game puts it: above the haks, below `development` and other loose
files. Each resource is read from **the game's own NWSync storage** (`nwsync` in
the game's user folder, downloaded to join the server), else from **Moonglow's
cache**. The custom talk table comes from the manifest too.

Moonglow only reads the game's storage and never writes to it, in a Sync, test,
or clean-up, because the game checks it at start-up and downloads everything
again if anything else changed it. It reads the storage while the game runs, a
moment at a time.

**Opening asks no server.** It uses the newest manifest here, whether Moonglow
or the game downloaded it. **Build › NWSync Content…** shows which, and how many
of its data files are in the game's storage, in Moonglow's cache, and not
downloaded.

**Sync** gets the server's latest manifest, then downloads into the cache what
neither store has, a few files at a time, checking each SHA-1. Files that the
manifest lists as over 256 MiB are not downloaded, and the log says so. It runs
while you work, as long work in the Status Bar (Sync NWSync Content, data files
done, and a bar). To stop it, reopen the window from the Build menu or Quick
Open and click **Cancel**. Downloaded files stay, so the next Sync continues.
When done, the layer is reloaded. If the server cannot be reached, the newest
manifest here is used, and the log says so. Resources not yet downloaded cannot
be read (the log says so): Sync first.

**Haks.** The game loads no hak files for a server with a manifest, because the
manifest holds their content. So a listed hak missing from disk is not reported.
With an [origins file](#publish-to-nwsync) on the server
(`manifests/<sha1>.origin`), only the haks that it names come from NWSync, and
others are still reported. Haks on disk are also read, under the manifest, as
the game would, except those newer than the manifest.

**Your newer files win.** A listed hak on disk (your `hak` folder, the game's,
or a Workshop item's, as the game finds it) that is newer than the manifest is
your work in progress. It is read over the manifest, shown above the NWSync
layer, and used by every test instead of being written from the manifest.

- The manifest's time is when the game registered it, if read from the game's
  storage, else when Moonglow's cache kept it.
- The custom talk table follows the same rule. A newer project talk table
  (`src/tlk/*.tlk.json`), or one in `tlk`, comes from disk, with its feminine
  table.
- Each such file is named in the log, in **Newer on disk** in the NWSync Content
  window, in `mg`'s warnings, and in its server's notes ("hak x on disk is newer
  than the NWSync manifest: used over it").
- Older files stay silently under the manifest, as in the game.

To take the manifest's copy again, sync (to get a newer manifest) or move your
file away. This is Moonglow's rule, not the game's: a player's game reads the
manifest over every hak.

**Turning it off for yourself.** A server named in the team's `moonglow.toml`
applies to everyone. `source = ""` under `[nwsync]` in your
`.moonglow/user.toml` turns it off for you, so haks and talk table come from
disk. `mg serve`, `mg test`, and `mg watch` take `--no-nwsync` for one run.

**The cache** is `nwsync` in Moonglow's cache folder: `~/.cache/moonglow`
(Linux), `%LOCALAPPDATA%\Moonglow\cache` (Windows), or
`~/Library/Caches/Moonglow` (macOS). `[nwsync] cache` in your
`.moonglow/user.toml` moves it. `data/` and `manifests/` are laid out as in the
server's repository. `latest/` holds a file per server with the newest manifest
it named when last asked (a repository's `latest` is one file). Also:

- `haks/`: haks written for testing.
- `written/`: which hak is which, per manifest.
- `used/`: an empty file per manifest, timestamped at last use, for Clean Up
  Cache.

**Command line and plugins.** `mg nwsync-status MODULE` reports what the window
does (`--online` first asks for the latest manifest). `mg nwsync-pull MODULE`
downloads (`--sample N` for only N data files, to try a server). Both take
`--source URL` for a server the project does not name. Since plugin API 0.11,
`mg.nwsync.status()` gives the same state (see [the plugin API](17-plugin-api.md#mgnwsync)): source, manifest in the game data, haks it
holds, your newer files, data not downloaded (as the window last looked), and
any Sync under way. It never includes the sign-in.

### A private server

Some servers serve only signed-in users. Sign in with a token
(`Authorization: Bearer`) or a user and password (`Basic`), in **your own
`.moonglow/user.toml`**, never the team's `moonglow.toml`:

```toml
[nwsync]
host = "nwsync.example.org"   # the server the sign-in is sent to
token = "…"                   # or: user = "…" and password = "…"
```

The sign-in goes only to `host`. You can omit `host` if the same file names the
source (`source = "https://…"`). Moonglow never takes `host` from the team's
file, because a checkout naming another server would get your token. It is never
sent:

- with a redirect to another server, port, or scheme.
- over plain `http://`, except to this computer (`localhost`, `127.0.0.1`).

With a sign-in set, an `http://` source on another computer is refused, since
anyone on the way could read the sign-in. So is a user and password in the
address (`https://user:password@…`).

A token, user, password, or host in the team's `moonglow.toml`, or in a project
file beside a `.mod` (which has no `.moonglow/user.toml`), is not read. The log
and `mg` name the file and line. Remove it and have it replaced on the server,
since everyone with the checkout has it.

Keep `.moonglow/` out of version control. Moonglow puts a `.gitignore` of `*` in
it. A `.moonglow/` that you make by hand needs one too, and the log warns if it
has none.

The token is never shown in the log, messages, `mg` output, or JSON. Build ›
NWSync Content… says *Signed in with a token from .moonglow/user.toml*.
`mg nwsync-status --online` and `mg nwsync-pull` say *signed in with a token
from .moonglow/user.toml* (JSON: `"signed_in": "a token"`). If the server
refuses, the message says that the sign-in was refused or that the server asked
for one.

No environment variable holds it: the sign-in is bound to a host that your file
names, while a variable would follow any source a checkout names. On a build
machine, write `.moonglow/user.toml` from the machine's secret before running
`mg`.

### Testing with NWSync content

The game's server, and the game when it runs a module itself, read hak files,
not NWSync. So before **Test Module**, **Test From Here**, `mg serve`,
`mg test`, or `mg watch --serve`, Moonglow writes the server's haks from its
manifest into the cache and gives them to the game.

**What goes in each hak:**

- With an origins file, each named hak gets exactly its listed resources (the
  copy of each name that won from that hak).
- A module hak that the file does not name, or a disk hak newer than the
  manifest, comes from disk.
- A hak that the file names but the module does not list is not written, since
  the game loads only the module's haks. `mg nwsync-haks --all` writes them.
- Without an origins file, the manifest's resources, except talk tables, are
  spread over the module's haks that are **not on disk**, each resource in one
  hak. Each hak stays under 2 GiB (no entry can start 2 GiB or more into a hak).
  If the manifest does not fit, you get an error.
- A disk hak is your file, perhaps unpublished, so it is never replaced by a
  guessed slice. It is used from disk, and Moonglow says so. On the server, a
  disk hak listed above a written one therefore wins, though the game data reads
  the manifest over older haks. For an exact copy, have the server publish its
  origins file. If every hak is on disk, nothing is written.

**Talk table.** If the manifest has the module's talk table (`world.tlk`), it
wins over the project's table and the one in `tlk`, as in the game data, unless
the disk one is newer. Its feminine table (`worldf.tlk`) comes from the same
place.

**Written once.** Cached haks are kept by content and written identically
(resources in name order, no build date), so the next test writes nothing, and a
newer manifest rewrites only changed haks. The first time, a persistent world is
gigabytes and takes minutes. The window shows the job, with progress and
**Cancel**, also in the Status Bar. `mg` reports progress.

**Not downloaded yet.** If data is in neither the game's storage nor the cache,
the test stops before writing anything. Sync first (or use `mg nwsync-pull`).

**Where the game finds them.** `mg serve` and `mg test` hard-link the haks into
the server's folder, where they stay while it runs, whatever cache cleanup does.
Without hard links, they are links or copies. The folder also links your
`development` folder, as `test-user` does.

**Serving from your own NWN folder.** With
`mg serve --dir YOUR_NWN_FOLDER --real-user-dir`:

- The module goes into `modules` as `NAME.moonglow.mod`, keeping your
  `NAME.mod`.
- Haks and talk tables are symbolically linked into `hak` and `tlk`, or else
  copied.
- A later run can update a link and reuses an identical regular file. If the
  bytes differ, it stops and names the file, even if it looks like an earlier
  copy.
- To keep both versions, omit `--dir` and `--real-user-dir`.

**What Test Module does with your user folder.** For haks from NWSync, Test
Module (and Test From Here) starts the game with Moonglow's `test-user` folder
in its cache, rebuilt from your user folder at every test:

- **Everything at the top of your folder except `hak`, `tlk`, and `nwn.ini` is
  linked**: folders (`localvault`, `saves`, `modules`, `logs`...) and files
  (`settings.tml`, `nwnplayer.ini`, `cdkey.ini`...). So characters, saves, logs,
  and settings that the game writes land in your own folder, as in any Test
  Module (and Aurora's).
  - Folders are symbolic links, or junctions on Windows where those fail.
  - Files are symbolic links on Linux and macOS, and hard links on Windows.
    Where a hard link fails, they are symbolic links. Where those fail too
    (another drive, no right to make links), they are copies.
  - Links and copies are remade each test. A copy follows your file, but what
    the game saves into a copy is lost.
- **`hak` and `tlk` are `test-user`'s own folders**, linking this module's haks
  and talk table: those written from the manifest, and listed ones of yours. A
  newer one of yours is linked, not written. A project's JSON talk table becomes
  a `.tlk` in the cache. The game finds haks in its own folder or a Workshop
  item itself.
- **`nwn.ini` is a copy** without the `HAK` and `TLK` lines of `[Alias]`, which
  would point the game elsewhere. It is recopied each test, so options that the
  game saves there are lost.
- **Folders and files that the game creates** and you lacked stay in `test-user`
  from test to test.

Making `test-user` changes nothing in your folder. Only the game's writes
through the links do.

`mg nwsync-haks MODULE` writes the haks and talk table without a test, and says
what it wrote and how long it took:

- `--out DIR`: into `DIR/hak` and `DIR/tlk`, hard-linked where possible, for
  your own server.
- `--copy`: copies instead.
- `--jobs N`: how many haks are written at once (default 4).

### Cleaning up the cache

**Clean Up Cache…** shows which manifests, haks, talk tables, and data files can
go. Choose **Remove** or **Keep Everything**. The game's NWSync storage stays
intact. Moonglow keeps:

- the module's manifest and pinned manifest, and the latest from each server.
- the last three you used (change `keep` under `[nwsync]` in the project file).
- files changed in the last hour, so a download can finish.
- older files that a recently used manifest needs.

If the module's manifest or pinned one cannot be read, all data files are kept.
Other unreadable recent manifests are skipped and reported.

**Cancel** or closing the module stops the scan, cleanup, or sync before the
next file. A canceled scan offers nothing to remove. Cleanup removes old
manifests first, so those left keep their files. Check the log and run it again
to finish.

From the command line, `mg nwsync-cache-prune [MODULE] --dry-run` previews, and
omitting `--dry-run` removes. Use `mg nwsync-prune` for a server's repository.

## Long work

These run in the background: Compile All Scripts, Compile Models, Build Module
(its Build button), Verify Module, the Round-Trip Check, Publish to NWSync, Find
Instance, Find and Replace Text, and the Hak Pak Conflict Analysis. A small
window names the work and shows progress (`40 of 312` under the bar), and the
right of the Status Bar shows its name and a bar.

- **Cancel** in the window's footer, or **Escape**, cancels. Canceled work
  changes nothing.
- Meanwhile, the rest of the window takes no input. Results (such as compiled
  scripts) then go in as one step, which Undo takes back.

Moonglow instead waits for the build before saving (Options › General) and the
compile before a test run, since saving and testing need them. A module dropped
on the window, Open, Close, and the window's close button do nothing until the
work is done or canceled, and the log says that it is still running.

## Verify Module

Verify needs the game data, even for plugin checks. If the game could not be
loaded, Verify opens the Log to explain: check the game folder in **Tools ›
Options › Folders**.

**Build › Verify Module** (or **Verify** at the right end of the Top Bar) logs
what is missing and what is wrong with the module's custom content, as errors
and warnings. It lists them in **Problems** too, under a **Verify Module**
heading, each with its resource as the place. Enter, a double-click, or the link
goes there. An offered fix has a button beside the finding. Problems comes to
the front if anything was found.

Verify writes no file of its own. With findings, the summary line says they are
in Problems, where a right-click copies or saves them (heading: **Save These
Findings As…**). Filter them at the top of Problems (see [Filter the findings](02-main-window.md#filter-the-findings)). **Clear Log** (on the log's
tab bar, or View › Clear Log) empties the log before another run.

A [project](03-modules.md)'s tree holds scripts as sources, since compiled
scripts are build output. Verify compiles in memory the scripts that the
project's build compiles, so a source that compiles satisfies a script
reference, and one that does not is reported as not compiled (an error). Verify
writes nothing.

**Leaving things out**, such as hak tileset errors that you will not fix:

- In **Options › Verify**, uncheck a group or check, or name a hak, tileset,
  glob of haks, or glob of resources.
- The project file's `[verify] skip` adds the team's exclusions to yours.

Excluded things are not checked, so excluding the tilesets and models of many
haks is much quicker. So that nothing unchecked looks clean, the summary names
each exclusion with its resource count and source
(`ashto_*.mdl (36 resources, from the project and Options)`). The log warns if
one leaves nothing out, or Verify cannot read a word of the project file.

**Fixes.** Where the right change is plain, a button beside the problem (in the
log and Problems) names it. **Fix All (n)** in Problems sits beside the first of
several findings of a check. A check mark and **Fixed** then replace the button.
The fixes:

- **Retag the other as …**: a tag that the project wants unique.
- **Move the variables to the GIT**: an area's variables in its ARE.
- **Remove the variable**: a file-kept variable that only scripts set
  (`var-runtime`).
- **Take the transform off**: a static placeable's visual transform, which the
  game does not draw (`static-transform`). To have it drawn transformed, uncheck
  Static in its Properties instead.
- Whatever a plugin's check offers.

Nothing changes until you click. A fix is one step that **Undo** takes back,
after which the Verify Module heading says "Changed since the check: not
counted". A fix is worked out from the module as it was at the run. If its
target changed since (by hand, or by another fix that did more than set fields
and remove items), the log says so, and another Verify offers it again.
Item-removing fixes follow one another: after one of an object's two variables
is removed, the other fix still finds its own. Only the last run's fixes are
offered. Clear Log removes them with the lines, also in Problems, where the
findings stay without buttons.

**Missing resources** are named but exist nowhere.

- **Errors:** scripts, conversations, and areas that areas, placed objects,
  conversations, or the module name. Never-compiled scripts are errors too.
- **Warnings:**
  - what a blueprint names, which matters only once it is placed.
  - sounds and portraits. A sound only as `.bmu` is also missing
    (`only mg_snd.bmu is there, which the game does not look for`). For a placed
    sound, a sound blueprint, and `PlaySound`, the game looks only for `.wav`
    (read in the game). A conversation line's sound is assumed to work the same,
    but this was not read.

The log lists errors, then warnings, then objects whose blueprint the module no
longer has (one line per blueprint, with count and areas). These are not faults:
a placed object has all it needs and works in the game, as in many modules,
BioWare's too. Only placing more and Update Instances need the blueprint.

**Custom content** covers the module, the haks in your `hak` folder, `override`,
and `development`. Each problem names the hak or folder, file, and row, column,
section, or object. Most crash Aurora with an access violation that names
nothing:

| Problem | Where it shows |
| --- | --- |
| Tileset counts wrong: `[TILES]` or `[GROUPS]` below the number of sections (`set-count`, error). A tile, group, terrain, crosser, or rule count past the last section (warning, and it can be garbage, `Count=1869573190`, and `set-hole` names the holes it calls for). Terrain, crosser, or rule sections past their count (warning). | Aurora: "Range Check Error" opening an area. Otherwise, the game reads up to the count only. |
| Tileset with bare LF line ends instead of CRLF (Linux or macOS editors), or a line over 255 characters. | The game's server never finishes loading a module using it if the file is all LF, has more than 256 bytes after its last CRLF, or has a line over 255 characters (any ending, and the error names it). Other LF lines are read as CRLF (warning, naming the first). |
| Tileset hole: a missing `[TILEn]` section, a tile without `Model=`, or a missing terrain, crosser, or rule section. | The game and Moonglow draw the tile as nothing, with no walkmesh, and read the rest. An area's problems name the holes it uses. |
| Tile model missing | Aurora crashes painting it. |
| Group whose first tile is `-1` or shared with another group, or naming a missing tile | The group does not paint, or Aurora crashes. |
| Tileset door type not a row of `doortypes.2da` | No door appearance. |
| Material (`.mtr`) naming a texture over 16 characters | Aurora: "Pure virtual function called". |
| The load order's material (`.mtr`) naming a texture (`texture0` to `texture5`, not `null`) that no layer has as `.dds`, `.tga`, or `.plt` (`mtr-texture`). Error for `texture0` (color), warning for other maps. | Drawn untextured, or without that normal, specular, or other map. |
| A custom head names another head's palette texture (`.plt`) and has no PLT of its own (`head-plt`, warning). A PLT for the same head, race, and gender at phenotype 0 also works. Verify checks each model once, even if no creature uses it. | The preview can show the texture while the game shows a silver head. If the texture fits the whole head, add a copy under the name in the warning. Keep the original. For example, if `pmh0_head245.mdl` names `pmh0_head298.plt`, copy it to `pmh0_head245.plt`. |
| Custom one-channel luminance `.dds` (standard header, uncompressed, gray, `dds-luminance`, warning) that the game uses: no `.plt` of its name in the load order (colored creature and item parts use the PLT), no higher-folder `.tga` in its place. | Wrong colors in the game: gray 60 is blue, 128 dark red, 0 and 255 black. Moonglow draws it gray. Save as DXT1 `.dds` or true-color `.tga`. |
| Item naming no model (`item-model`, warning): an item blueprint, an item held or worn by a blueprint or area creature, or one lying in an area. A blueprint's entries name item blueprints. A placed creature's entries are the items. None of its models is in the load order (`ItemClass` and part number, a cloak's model, or a composite's three pieces), and the base item's `DefaultModel` is empty or missing. Armor (part of the body) is not checked. Names the creature, or the area for a lying item. | The game cannot make it. An area with a creature holding or wearing it never finishes loading: the client stays on the loading screen, its log saying "CreateItem: Model … nor the default model could be loaded". |
| Shader program that does not compile ([details](#shader-programs)) | Meshes using it are magenta. |
| 2DA row with more cells than columns (two rows run together) | Aurora access violation. The game drops the extra cells. |
| `baseitems.2da` over 256 rows, `lightcolor.2da` over 32 rows | Aurora fails. The game is fine. |
| 2DA string reference past the end of its talk table (also item property tables and the `Name` of tables they name) | "Bad Strref" |
| Hak 2DA row naming a missing or blank row of another table ([details](#2da-rows-and-class-spells)) | Feat, spell, or class missing or wrong in the game (warning). |
| Class spells disagreeing with module or hak tables (`2da-spells`, [details](#2da-rows-and-class-spells)) | No spells for the class. An NPC that the package levels up skips the spell (warning). |
| Custom talk table that the module names but that is not in the haks, module, or `tlk` folder, including one named with `.tlk` or, on Linux, differing in case | The module does not load. |
| Hak 2DA hiding another hak's longer copy | Extra rows lost. Is it an older copy? |
| Creature, placeable, door, or item naming a missing 2DA row or model | Aurora's area view crashes. In the game: no appearance, or a crash (a creature with a missing class). |
| Waypoint Appearance with no flag model in `waypoint.2da` (warning) | No flag in the area view. The game draws no waypoint. |
| Creature, placeable, door, or encounter of the PC faction. A factionless creature, placeable, or door, read as PC (warning). Not triggers: Aurora gives a trigger faction 0 if its blueprint has none. | The PC faction is for players. The game makes the creature Hostile, and creatures treat the others like players. |
| Static placeable whose file has a visual transform (warning) | The game draws it without, merged into the tiles. Uncheck Static to scale, tilt, or move it. |
| Static placeable (placed or blueprint) with a tint variable (`tdod_tint`, `tdod_tint_<mtr>`: warning, `static-tint`) | The game draws it untinted. To tint it, uncheck Static. |
| Placeable (placed or blueprint) whose shader parameters store a `tdodTint` for a material that its tint variables also tint (warning, `tint-stored`) | The Domains of Dread's script applies the variables' tint over the stored one at load, so the stored one never shows. Remove one. |
| Placeable (placed or blueprint) with Appearance past row 65535 (error, `appearance-range`) | The game carries the placeables.2da row as 16 bits: row 65536 draws as row 0, and 65537 as row 1, silently. |
| Area with variables in its ARE (as Moonglow wrote them before 1.34.3) | The game reads the GIT, so scripts get 0. Opening the area's Variables, or the fix, moves them. |
| Tile model with a `replace_tex` texture and `Tile_ReplaceTex` 0 or past `replacetexture.2da` (error, `tile-replace`) | The game crashes loading the area. Choose a row in Tile Properties' Replacement texture. |
| Neighboring tiles that do not fit (warning, `tile-seam`, [details](#tile-seams)) | A step, gap, or cut-off terrain, or a road or stream ending at the edge. The area loads as it is. |
| Area music or ambient sound, or a placed or blueprint sound, that the game cannot play (warning, `sound-silent`, Objects group, [details](#silent-sounds)) | Silence in the game, though Moonglow plays it. |
| Area `MusicDelay` (GIT, milliseconds) of 1 to 99 or -1 to -99 (warning, `music-delay`, Objects group). Moonglow 0.1.0 to 5.6.0 stored delays typed in Area Properties this way. | An imperceptible delay. The warning suggests the seconds meant (`90 s was probably meant`): set them on Area Properties' Audio page. Verify changes nothing. |
| Area transition trigger (`Type` 1) with clockwise corners or left at another level (warning, `transition-hidden`, Objects group, [details](#hidden-area-transitions)) | The game draws a transition only with counterclockwise corners near the ground. Undrawn, it cannot be clicked or used ([Areas](04-areas.md#placing-objects)). |
| Invalid or repeated [object UUID](05-blueprints.md#object-uuids) (`object-uuid`, warning). | The game expects a string with lowercase hex digits and dashes. Two loaded objects cannot keep the same ID. Check which one your scripts need, then clear or replace the other ID. |
| Tag that the [project file](03-modules.md#the-project-file-moonglowtoml) requires to be unique (`[tags] unique`) on several areas or placed objects, or unique per area (`unique_in_area`) on several objects of one (warning, `tag-unique`). | `GetObjectByTag` finds only one (for example, a copied start waypoint left behind keeps new characters there). The fix gives the others tags of their own (`TAG_2`, `TAG_3`…). An area keeps its tag. Check what scripts look for. |
| Area in the [claims table](03-modules.md#protected-areas) marked merged but missing (`claims-merged`), or with a different Tag (`claims-tag`). Errors. | First visits are kept by ResRef, positions by Tag. Players who were there lose them. |
| [Typed-text lines](03-modules.md#text-typed-into-the-talk-table) (`[talk]`) a tenth or less left (warning, or an error with none left). `mg tlk-alloc` map lines inside them. Two builders' parts that share lines. You without a part where others have one (`talk-range`). | When used up, typed text stays in the file. A key and a typed text, or two builders' texts, get one line. |
| [Palette groupings](03-modules.md#palette-groupings) (`[palette.*]`): a key, `from` file, or entry that Verify cannot understand (`palette-rules`). A group, of the standard or custom palettes offering it, that no blueprint falls in (`palette-group-empty`). `from` blueprints that do not exist (`palette-list-missing`). Warnings. | Grouping works without what is not understood. Empty groups are hidden. A blueprint listed under another ResRef is not in its group. |
| With game blueprints hidden (`[palette] stock = "hide"`, [The game's own blueprints](05-blueprints.md#the-games-own-blueprints-stock)): area objects placed from one, with area and place (`stock-blueprint`). Game blueprints are those from the game's files, not from the module, a hak, or the override. Warnings. | The palette omits the blueprint, but the object stays. Make a module or hak blueprint and update the object from it. |
| [Walkmesh bake](03-modules.md#baked-walkmeshes) (`[bake]`): bad rules or rows file, or the game's table already has rows in its range (`bake-rules`). A rows-file row that the haks' `placeables.2da` lacks or has with another model (`bake-row-pending`). A row or baked model that no placeable uses (`bake-unused`). Warnings. An unreadable rows file is an error. | Until the build adds a row, the game draws nothing for its placeable, though Moonglow draws it as the build will. Saving offers to tidy unused rows. |
| Tile model over 10,000 faces | Can crash Aurora when painted. |
| Hak over 2 GiB with files starting past that mark | The game cannot read them and skips lower haks: a 2DA reads empty, and a script does not run. Aurora and nwsync cannot read them. |

Moonglow reads such haks as the game does: it lists files past the mark but
cannot open them. Move them to another hak. The [hak editor](03-modules.md#the-hak-editor) reads them where they lie, so you can
extract them, or remove them and use **Save As…**.

A missing 2DA row is a warning on a blueprint and an error on a placed object.
Waypoint flags and parts with no model are always warnings. Otherwise, the
table's severity holds. For example, `appearance-range` is an error even on a
blueprint.

Haks that hide the game's own longer 2DA are not reported, as pre-Enhanced
Edition haks do it routinely. An object that names a lost row is reported
instead.

Results for hak models (text problems, tile faces) are cached beside the
compiled shader programs, so the next Verify reads only changed haks (another
time or size) and checks a hundred model haks much faster. A new Moonglow
release reads them all again.

Enabled [plugins](15-plugins.md) add their checks and findings, so a team's
rules (naming, required scripts) and fixes join Verify Module.

**From a terminal,** `mg verify` does the same. For pipelines,
`mg --json verify` writes JSON (see [Command-line tools](11-command-line.md)),
each problem with its check's id (`set-model`, `2da-row`…). `mg checks` lists
checks and groups.

`mg verify --skip WHAT` leaves things out, comma-separated:

- a group: `references`, `tilesets`, `models`, `2das`, `objects`, `module`,
  `plugins`.
- one check: `set-hole`, or a plugin's (`example.tag-conventions/tag-case`).
- missing references of one category: `references:creatures`.
- missing references only in your own content (override folder, userpatch.ini
  haks, Workshop items): `references:override`, `references:userpatch`,
  `references:workshop`, or all three, `references:local`.
- a hak (`tdod_tiles01.hak` or `hak:tdod_tiles01`), or haks matching a glob
  (`hak:cep2*`, `hak:cep2_{core,tex}`, `cep2*.hak`), on the whole name without
  `.hak`.
- the `override` or `development` folder.
- one resource: a tileset (`ttr01.set`, with its tile models), a 2DA, or a
  model.
- resources matching a glob (`ashto_*.mdl`, `[tz]cn01.set`,
  `c_horse_pack?.mdl`), on the whole name with extension (`*.set` matches no
  model).

Globs work as in `[used]`, ignoring case:

| Sign | Matches |
| --- | --- |
| `*` | any letters, or none |
| `?` | one letter |
| `[abc]` | one of these letters |
| `[a-z]` | one letter in the range |
| `[!abc]` | one letter not listed |
| `{a,b}` | one alternative (`{helm,ashto}_*.mdl`) |

Only resources and haks take globs. Name groups, checks, and reference
categories in full. A glob there, or an unreadable one (`[tz.set`, missing `]`),
is refused. The project file's `[verify] skip` accepts the same things ([The project file](03-modules.md#the-project-file-moonglowtoml)), and both apply.

**What was left out.** JSON `skipped` has an entry for each, with `from`:
`project`, `--skip`, or both (`"from": ["project", "--skip"]`).

- A resource or glob has `matched`, the resources left out (`"ashto_*.mdl":
  {"from": ["--skip"], "matched": ["ashto_256.mdl", "ashto_257.mdl"]}`), found
  among the module's resources and custom content (haks, override, development).
- A hak glob lists haks in `matched` as `hak:NAME` (`"hak:cep2*": {"from":
  ["project"], "matched": ["hak:cep2_core", "hak:cep2_tex"]}`).
- Text output has a line for each, with resource (or hak) count and source
  (`left out\tashto_*.mdl (2 resources, from --skip): not checked`).

A resource, glob, or hak that leaves nothing out warns on stderr or in JSON
`notes` (`nothing_*.mdl (from --skip) leaves nothing out: no resource of the
module or its custom content matches it`). It is not an error, since a team list
may name content that one module lacks. An unreadable project-file word warns
every run, with its line, and is not left out. `mg verify --timings` shows where
time went.

**Fixes from a terminal.** A finding's `fix` in JSON is an edit file for
`mg apply`. `mg verify --fix CHECK` applies that check's fixes and saves
(`--dry-run` only lists them). An unknown check (mistyped, or a missing
plugin's) fails the command, so a pipeline does not read it as nothing to fix.

**Models kept as text** (ASCII, not compiled) in a hak, override, or module are
read as the game would (`mdl-text`). Compiled models are not. Findings name the
line.

- **Errors:** what the game refuses or crashes on, such as a point-to-point
  emitter without its reference node, or a node without a type or name.
- **Warnings:** what it would misread, such as a missing `endnode`, a second
  node of a name with children hung on the first, more than four bones on a
  vertex, or a line of white space among skin weights (an unweighted vertex).
  Compile Models names this too, but logs only a model's first three notes, by
  line, so it may omit it.
- Verify names a model's first five warnings, and not keywords that the game
  skips (old content is full of them).

**Build › Compile Models** compiles the module's own text models against their
supermodels (module, haks, or game), in the background as one undo step. A model
with errors, no nodes, or no supermodel stays text, and the log says why. The
log also shows compiler notes (three per model) and linter notes that Verify
omits: what the game or nwnmdlcomp does not read, such as `setfillumcolor`, and
names longer than a resource name. The hak editor's Compile Models does this for
a hak, `mg pack --compile-models` for a folder, a nasher project's Pack when its
project file asks, and `mg model compile` for one file.

### Shader programs

A program is named by a material (`customshaderVS`, `customshaderFS`), is a
hak's `.shd` program, or is a stock program broken by a hak's copy of a stock
include (`inc_lighting`). The finding gives file, line, the compiler's message,
and the programs broken. Looping includes, or over 8 MB of included text
(repeated includes), are reported at the include.

Verify compiles programs as players run them: at the highest settings, then at
Performance and Low shader quality, with enhanced lighting off, for an opaque
material, and with 3 lights. A failure in only one is labeled
(`fs_water (fragment, at Low shader quality)`). Compiled programs are cached, so
later runs compile only changes.

### 2DA rows and class spells

**Rows naming missing rows**, such as a feat's required feat, a spell's feat, a
race's appearance, a package's class, an appearance's footsteps, or an item
property's cost table (a blank row is padding). Verify checks, by kind (feat,
skill, race, or class), some sixty columns of twelve tables, the feat, skill,
and spell lists that a class, race, or package names, and class requirements. It
also reports missing tables (a class's feat list, bonus feats, spells, or saves
table, or an item property's subtypes). A cell that a hak keeps as the game has
it, wrong in the game's table too, is not reported (seven appearances name
footstep 30 of 18).

**A class's spells** are checked where `classes.2da`, `packages.2da`,
`spells.2da`, `domains.2da`, or a package's spell table is the module's or a
hak's. Reported:

- a spellcasting class's `SpellTableColumn` naming a column that `spells.2da`
  lacks.
- a spell that a package's `SpellPref2DA` table prefers but its class cannot
  learn (no level in the class's `spells.2da` column, and, for a domain class,
  no domain grants it).
- once, with a count, a game table whose package's class can no longer learn
  some spells because a hak's `spells.2da` removed them.

Faults that the game's own tables also have are not reported.

### Tile seams

A seam is a corner with a terrain or height, or an edge with a crosser (road,
stream), on one tile but not on its neighbor. It can come from hand editing,
scripts, a plugin's `area:set_tile`, the tiles palette's Exact Tile, or other
tools. The warning names both tiles and what each has.

A tileset's own group seams are not reported: disagreement among its tiles
(ttu01's two-tile group), or, outside the group, a corner they disagree on or a
crosser that no ungrouped tile has. Missing tiles and holes are for the area's
problems.

Painting in Aurora or Moonglow picks fitting tiles, so it makes no seam where
the tileset has such tiles. To fix one, repaint the corner or crosser, or choose
fitting tiles. In the game's 1,462 areas, two Tyrants of the Moonsea ship areas
have eight seams (plain deck beside a gangplank, where the tileset has the same
deck with one), and Darkness over Daggerford has one (a sandbank ending at a
cliff).

### Silent sounds

**Area music and ambient sound.** Verify checks `MusicDay`, `MusicNight`, or
`MusicBattle` rows of `ambientmusic.2da`, and `AmbientSndDay` or
`AmbientSndNight` rows of `ambientsound.2da` (the haks' table over the game's).
A row is reported if:

- its `Resource` is missing.
- the file type is one that the game ignores there (music only as `.wav`).
- the content does not play there (a WAVE as music, or MP3 under `.wav` or WAVE
  under `.bmu` as ambient sound).
- it is neither WAVE nor MP3.
- the row is past the table's end.

**Placed sounds and sound blueprints**: each listed sound is checked for MP3
under `.wav` without the `BMU V1.0` header (bare, tagged, or in a WAVE), no
sound at all, and a stereo WAVE on a positional sound. Missing or `.bmu`-only
sounds are missing references (above).

Findings name the area or blueprint, field and row, or sound:

- `Music mg_track.bmu is a WAVE, which the game does not play as music (it must
  hold MP3)`
- `Sound mg_wind.wav is stereo, which the game does not play from a positional
  sound (make it mono, or the sound area-wide)`
- `Music mus_wc_ruralguitar is a name longer than 16 characters, which the game
  does not find`

The 16-character limit on `Resource` was read for music and applies to ambient
rows too.

**Not reported:** row 0 or a blank `Resource` (no music), stingers (`Stinger1`
to `Stinger3`), and stereo MP3, which was not seen to play or not play.

**Silent game content** (three cases, as read in the game):

- `ambientsound.2da` row 200 (`al_mus_throne2.wav`, MP3 under `.wav`).
- Wyvern Crown of Cormyr music row 83 (`mus_wc_ruralguitar`, the same track that
  plays as `mus_wc_ruralg`).
- the positional blueprints `lavalakeloop` and `sludgelake`, stereo IMA ADPCM
  WAVEs: silent as shipped, heard if made area-wide. Hordes of the Underdark's
  `q3_area_sanctum` places one.

A positional sound is silent with any stereo WAVE (PCM and IMA ADPCM were read),
at any distance. All this was read in the game: battle music as music (started
by script, not tried in real combat), and placed sounds as `PlaySound` sounds.

**Files to use** ([Area sounds](04-areas.md#area-sounds)):

| Use | File |
| --- | --- |
| Music | `.bmu` with MP3 (with or without `BMU V1.0` header, or in an MP3-format WAVE) |
| Ambient sound | `.wav` with PCM or ADPCM WAVE, or `.bmu` with MP3 |
| Placed sound | `.wav` with a WAVE (mono if positional), or MP3 behind the header |

Each file is read once per run, only its first bytes (at most a mebibyte for
bare MP3), however large. `--skip sound-silent` leaves the check out.

### Hidden area transitions

The game neither shows a clockwise trigger (seen from above) under the pointer
nor lets a player click it: `its points run clockwise`.

Verify also flags, as possibly hidden, a trigger left at another level: no
corner is within 1 m of the walkable ground under it (each corner's
`ZPosition` + `PointZ`). This happens when the ground is raised or lowered
under it, when it is moved with the blue arrow or Adjust Location's Z, or when
Aurora pasted it: `an area transition left at another level, which the game
may neither show under the pointer nor take a click on: none of its points is
within 1 m of the ground (the nearest, point 1, is 1.98 m below it by its
ZPosition + PointZ)`.

Why 1 m: closer than that, visibility depends on the place, for unknown reasons.
On flat ground, 0.1 m off hides one. On a slope in Darkness over Daggerford's
`c1ar1900_lizard`, one shows 0.6 m up but not 1 m. The game's own transitions
0.23 to 0.31 m off show.

Not reported: a single corner off the ground (the outline shows partly and takes
clicks), a corner over no walkable ground, or generic and trap triggers.

The fix, **Put the outline in order on the ground**, does in one undoable step
what **Redraw Polygon** does on the same corners: counterclockwise corners in
Aurora's order, the trigger at height 0, and each corner 0.025 m above the
ground. The game shows such transitions on every ground that it was read on.
`mg verify --fix transition-hidden` does it too.

The game's own modules are not flagged. `--skip transition-hidden` leaves the
check out.

## Round-Trip Check

**Build › Round-Trip Check** (like `mg roundtrip`, in the background) checks
that Moonglow keeps the module as it is:

1. Saves a copy of the module as it is in the window (unsaved changes included)
   to a temporary file.
2. Reads it back and compares every resource byte for byte.
3. Rewrites every GFF and 2DA and compares what it reads: fields and cells,
   including fields that Moonglow has no name for. A GFF written twice must
   match.

The log says how much was compared and names each difference. A file unreadable
as its name's type (no GFF under a GFF name) is kept as is, never rewritten, and
named. The module and its file are untouched.

It does not ask the game or Aurora (the tests do, on the game's own modules).
GFF is compared by fields, not bytes, because Moonglow lays it out its own way,
as every edit does. Scripts, models, and other formats are kept as bytes and
compared as such.

## Test Module

**Build › Test Module** (F9, or **Test Module** at the right end of the Top Bar,
whose arrow has Choose Character) saves the module and starts the game on it.
Your first local character appears at the start location.

- The game finds the module by name in your user folder's `modules`, so save it
  there (File › Save As).
- The game uses that user folder (`-userdirectory`), with its characters,
  override, and settings (for NWSync content, see [Testing with NWSync content](#testing-with-nwsync-content)). For another, set it in Options ›
  Folders, or start Moonglow with `--user-dir FOLDER` for one run (see
  [Options](10-options.md)).
- With **Minimize Toolset on test module** (Options › General), Moonglow
  minimizes its window.

A Steam copy follows **Read Steam Workshop content** (Options › Folders), so
test and views match:

- **Off** (default): the game starts without Steam's app ID, as in Aurora, and
  should run without your Workshop items (tried only with Steam not running).
- **On:** it starts through Steam. If Steam is running, subscribed Workshop
  items load (textures and materials over the game's), as when started from
  Steam.

The log says which way each test started. (Before 5.1.0, a separate General
option started every test through Steam, so tests could show Workshop content
that the views left out.)

Other ways:

- **Test Module, Choose Character** (Shift+F9): the game's character selection,
  to use any character.
- **Test › Test From Here** (area right-click menu): starts at the clicked
  point, facing the camera's way, with the module as it is, unsaved. It
  overwrites `moonglow-test.mod` in `modules`, leaving your module and its start
  location.
- **Test › Test From Here, Choose Character**, below it, selects a character
  first.

The game runs as a separate program (`nwmain +TestNewModule`), as nwn.wiki
recommends. This avoids its listed problems with Aurora's F9: combat lag, AI
overflowing its time, and modules damaged by a game crash.

### Test Module with NWNX

The game alone cannot test a module whose project uses
[NWNX](11-command-line.md#nwnx) (`[nwnx] use = true` and your `home`, Linux):
`+TestNewModule` runs the game's own server, which never loads NWNX, so most
scripts would do nothing.

Test Module instead serves it on a private `nwserver` with NWNX in `test-server`
in Moonglow's cache (never your NWN folder), with the module, haks, talk table,
and linked `development` folder, as `mg serve` without `--no-development`. **The
game, on the module** in Options › Test Module does this. With **A command of my
own**, your command runs instead ([below](#a-command-of-your-own)), and Moonglow
starts no server.

Once the server reports the module loaded, the game starts on your user folder
and joins (`+connect 127.0.0.1:PORT +password …`) at the character list, with
your characters. The Log shows preparation, start, module load, the game
joining, NWNX output, and module log lines, and the status bar shows progress.
Checks before start are those of `mg serve`. An error is logged and nothing
starts.

**Quick start.** In [Options › Test Module](10-options.md#test-module),
check **Join with a chosen character**. Choose a character from your local
vault or a `.bic` file. Moonglow remembers your choice for each project.

Moonglow copies only that character to the server's vault (`-servervault 1`)
and leaves your file untouched. The game still asks you to select the one
character on the list. If you have no selection or the file is missing,
the game lists your own characters and the Log explains why.

**Stopping.** When the game ends, Moonglow tells the server `exit`. It stops
only the server and game of this test. While they run, the status bar shows a
job, and other tests are refused.

- Close the game, or choose **Build › Stop Test Server** (offered while the
  local server runs) to stop both, then test again.
- Stop Test Server does not stop your command's server. The next test, or
  closing Moonglow, does.
- Closing Moonglow stops them too. On Linux, they end with Moonglow, however it
  ends.
- On Windows and macOS, the game alone tests such a module, like any other, and
  the Log says once that NWNX runs only on Linux servers.

**A game already running.** A test first looks for one. Test Module checks
before saving, since writing under a game that has the module open makes it
report the module damaged. You are asked to close first:

- a game that Moonglow started for the last test and that still runs.
- a game it did not start (yours, or an earlier session's) on the same module
  (`+TestNewModule moonglow-test`, as tests start it).

Other games get a log warning, and the test continues. Close one first if it has
the module open. On Windows, Moonglow cannot tell what a game was started on, so
all are warnings. Moonglow never closes a game.

### A command of your own

Persistent worlds are often tested on their own server: with NWNX, a database,
environment settings, or WSL on Windows. In **Options › Test Module**, choose
**A command of my own** to make Test Module and Test From Here run your command
instead of the game. Type it as in a terminal.

- Test Module saves first. Test From Here writes a temporary copy.
- It runs in the module's folder through the system shell (`sh -c` on Linux and
  macOS, `cmd` on Windows).
- `{module_path}` is the module file or folder (the packed module for a nasher
  project, `moonglow-test.mod` for Test From Here). `{module_name}` is its name.
  They are filled in as is, so quote them if they can have spaces. The path is
  also in `MOONGLOW_MODULE`.

```text
wsl.exe -d Ubuntu -- bash -lc "~/start-nwnx-server.sh '{module_path}'"
bash -lc "~/nwn/server start '{module_name}'"
```

The window keeps working. Output goes to the log (error output as warnings),
which also says how the command ended. It runs until it ends, the next test of
either kind, or Moonglow closes.

The next test, and closing Moonglow, first stop the command and what it started,
freeing the port. If it ends leaving programs running (say, a background
server), the log says so, and they are stopped then too. On Windows, Moonglow
cannot find them after the command ends and leaves them.

With **Then start the game, joining the server**, Moonglow waits for a server at
**Server address** (default `127.0.0.1:5121`, the game's port on this machine),
asking as the server list does, for up to two minutes. Then the game joins
(`+connect`, plus `+password` with your **Player password**), as it joins Test
Module's [local server](#test-module-with-nwnx), and shows the server's
character list. With no answer, the log says so and no game starts. A WSL server
answers at `127.0.0.1` only if WSL passes UDP through to Windows (mirrored
networking mode). Otherwise, use WSL's own address.

Your command's server may answer before a module loads, and Moonglow cannot read
its log. For its own server, Moonglow checks that the module loaded: on Linux
from the console, on Windows from the new log and by asking for the running
module's name.

`mg serve` runs a module on the dedicated server from a terminal. `mg test` runs
its test scripts there and reports their assertions (see [Command-line tools](11-command-line.md)).

## Reloading haks and 2DAs

Without a restart, Moonglow picks up changes made elsewhere to:

- rewritten haks.
- 2DAs, models, textures, and talk tables added, changed, or removed in
  `override` or `development`.
- the module's custom talk table.

It looks shortly after the system reports a change, or every few seconds where
it cannot. **Reload haks, override and development when they change** (Options ›
Folders, on by default) turns this on or off, and **Tools › Reload Resources**
looks now.

Palettes, previews, and open areas redraw, the camera stays put, and the log
says what was reloaded. Open areas reload models and textures as when first
opened, without blocking the window: the area says "Reading area" and its name
while textures fill in.

## Area Statistics

**Build › Area Statistics** shows tiles, objects, and model memory for the area
shown last, in the **Resources Used** tab of the Bottom Dock, which comes to the
front. Its table, under the area's label, lists Tiles, Objects, Tile models,
Object models, Meshes, Triangles, Model memory, and Textures.

- Click a row, then use the arrow keys.
- Ctrl+C copies the row.
- **Close Report**, at the end of the dock's tab bar (also in the command
  palette), closes it, as does closing the module.
