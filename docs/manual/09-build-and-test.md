---
type: Manual Page
title: Build, verify and test
description: Build Module, publishing to NWSync and uploading it to the web server, a module's haks read from its NWSync server instead of hak files, long work, Verify Module and the fixes beside its findings, the Round-Trip Check, Test Module, reloading haks and 2DAs, and Area Statistics.
tags: [manual, build, verify, test, nwsync]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T21:29:40Z }
---

# Build, verify and test

## Build Module

**Build › Build Module** prepares the module for play and checks it, as
Aurora's Build does. Its window has a row of the tasks it can do:
**Unused**, **Missing Resources**, and **Compile**. The row also has
**Spell Check**, which is grayed, because Moonglow has no dictionary.
The window also has **Advanced Controls**. Advanced Controls shows,
under each task, the items that the task covers. Each item has a check
box of its own:

- **Compile**: this task covers these items.
  - The **Scripts**. If **Generate Debug Information When Compiling
    Scripts** is on in Options › Script Editor, the build also makes
    their debug files.
  - **Creature CR**: the build calculates the challenge ratings again.
  - **Encounters**: the build updates each encounter's creature list
    with its creatures' challenge ratings and appearances. It removes
    creatures that no longer exist from the list.
  - **Palettes**: the build makes the custom palettes again, as
    Aurora's Build and Refresh Palette make them. The palettes hold the
    module's blueprints and its haks' blueprints, by name. A name that
    comes from the talk table is kept as its `STRREF`. The entries of the
    override folder's blueprints go. The entries of blueprints that no
    longer exist go too. A plain save changes only the entries of the
    blueprints that you changed: see
    [Blueprints](05-blueprints.md#palettes).
- **Missing Resources**: this task lists the scripts, blueprints,
  conversations, models… that something in the module names, but that
  the module, its haks, and the game do not have. It lists them by kind
  (Areas, Creatures, Doors, and the other kinds), in two columns.
- **Unused**: this task lists the resources in the module that nothing
  uses: its **Scripts**, **Conversations**, and **Blueprints**. See
  [What counts as used](#what-counts-as-used).

By default, Compile and Missing Resources are on, and Unused is off.
Every kind under the tasks is on by default, and Advanced Controls is
closed.

The window remembers its check boxes and Advanced Controls, as Aurora
does. Moonglow keeps each change when you make it. Thus the change is
kept when you press Build, when you press Done, and when you close the
window in a different way. When you open the window again, it shows the
same check boxes and Advanced Controls. It also shows them after you
close Moonglow and start it again. One set of choices is for all
modules: a change that you make in one module shows in the next module
that you open. Aurora keeps these choices in the `[Build Module]`
section of its `nwtoolset.ini`. Moonglow keeps them in its own settings.

The window's foot has these buttons:

- **Build**: the main button. Enter presses it.
- **Mark as Used**: this button acts on the Unused result that is
  chosen in Problems ([below](#what-counts-as-used)).
- **Export…**: this button saves the findings as text, one line for each
  finding (`Error: x.nss: message`).
- **Done**: this button closes the window. Escape closes it too.

The build runs as [long work](#long-work) does. When the build is done,
the foot says how many errors and warnings it found, "in Problems"
([below](#build-modules-results)). If **Build module on save** (Options
› General) is on, every save builds first. This build uses the window's
defaults, not what is checked in the window. Thus every save also makes
the palettes again, as Aurora's Build does.

### Build Module's results

The results go to **Problems** in the Bottom Dock, under a **Build
Module** heading. The heading's counts are at the right of the dock's
tab bar. Errors come first. Each row has its severity, its place, and
its message. The place is a link that opens the resource. Its tooltip
says "Go to it". If the message is long, the row cuts it, and the
tooltip has the whole message.

To choose a row, click it. The arrow keys, Page Up, Page Down, Home, and
End move the choice. Enter or a double-click goes to the resource. A
right-click on a row chooses the row and opens a menu. Shift+F10 opens
the same menu for the chosen row. The menu has these commands:

- **Mark as Used**: only on an Unused result.
- **Copy**: copies the finding as one line, with its whole message.
- **Copy All**: copies every finding, listed under every heading.

Ctrl+C copies the chosen finding. While the build runs, the heading says
"Build Module is running". If the build finds nothing, the heading says
"No problems found", and the log says "No errors found". If **Build
module on save** is on, the results go to Problems in the same way.
Problems comes to the front, and the Bottom Dock opens only if the build
found something.

If the module changes after a build, the heading says "Changed since the
check: not counted". Its findings are then no longer counted in the
Status Bar's Problems switch. A right-click on the heading opens a menu.
A click on its **Problems Actions** button (`…`), at the right, opens
the same menu. Each command in it acts only on that heading's findings:

- **Copy These Findings**.
- **Save These Findings As…**: writes the findings into a text file, one
  on each line.
- **Remove from Problems**. Delete does this too, when the heading has
  the focus.

When you close the module, its findings leave Problems. Verify's
findings leave too. This is because if they stayed, a click on one would
open a resource of another module.

### What counts as used

**Unused** lists the module's scripts, conversations, and blueprints
that nothing uses. Advanced Controls chooses which of the three it
lists. A script has one line, whichever of its files the module has:
`Unused: x.nss (source and compiled)`, `x.ncs (compiled only (no source))`, or
`x.nss (source only (not compiled))`. A resource is used when one of
these is true:

- **A field names it**: for example, an event's script, a conversation,
  a placed object's blueprint, an inventory's item, or a store's item.
  The build reads these fields as Missing Resources reads them.
- **A script includes it** (`#include`).
- **A string in a script spells its name**. It does not matter which
  function the string is passed to: `ExecuteScript("x")`,
  `SetEventScript`, `CreateObject`, `ActionStartConversation`, or
  `SetLocalString`. A string in a comment does not count. A script's own
  name does not count. A name that a longer string quotes counts too
  (`ExecuteScriptChunk("ExecuteScript(\"x\", OBJECT_SELF);")`).
- **The game runs a script from its 2DAs**. The build reads the 2DAs as
  the module sees them: its own 2DAs and its haks' 2DAs, over the
  game's. The columns are these:
  - `spells.2da` ImpactScript: a spell's script.
  - `vfx_persistent.2da` ONENTER, ONEXIT, and HEARTBEAT: an area of
    effect's scripts.
  - `statescripts.2da` SCRIPTNAME: the script that a charmed, confused,
    frightened, dominated, stunned, or sleeping creature runs.
  - `traps.2da` TrapScript: the script of a trap that a script, a DM, or
    a player sets.
  - `disease.2da` End_Incu_Script and 24_Hour_Script.
  - `poison.2da` Script_1 and Script_2.

  `areaeffects.2da` names scripts too, but the game does not read it. A
  module that overrides the game's `nw_s0_fireball` keeps it, without a
  2DA of its own. A 2DA of the module's own also counts, if its
  [description](03-modules.md#a-tables-description) says that a column
  holds a script (`kind = "script"`). Such a table is one that a script
  reads with `Get2DAString` and runs with `ExecuteScript`.
- **What the module reaches in its haks or in the game names it**. For
  example: a conversation in a hak that a placed creature has, a hak's
  blueprint that a string creates, and what those name in turn.
  Kingmaker keeps its conversations and blueprints in its hak. This also
  covers the scripts that the game's own spell scripts name (Dirge's
  area of effect).
- **The project file names it** in `[used]` (below).

The build does not see a name that a script makes as it runs. Examples
are `ExecuteScript("ai_" + sMode)`, and a name that the script reads
from a variable or from a 2DA of the module's own. Name those in the
project file. To do this, choose the Unused result in Problems and click
**Mark as Used** in the Build Module window. Or right-click the result
and choose **Mark as Used**. Both need the module saved in a place where
the project file can go beside it. The command writes the name into
[the project file](03-modules.md#the-project-file-moonglowtoml)'s
`[used]`. Beside a `.mod`, the project file is `NAME.moonglow.toml`. The
command makes this file if there is none. The result leaves Problems,
and so do the other results that it names.

The **Counted as Used** button is on the Build Module heading in
Problems. The button is shown where the build was asked for its Unused results. It
opens what `[used]` names, with **Remove** beside each name. It also has
the kind, a field, and **Add**, for a name or a glob of a script, a
conversation, or a blueprint (`j_ai_*`, where `*` is any letters). A
glob follows the same rule as Verify's leave-outs: `*`, `?`, `[abc]`,
`[a-z]`, `[!abc]`, and `{a,b}`, and case is not important
([Verify](#verify-module)). Enter
adds too. Aurora never reads or writes the file, so the marks stay when
the module is saved in Aurora. `mg used` does the same from the command
line.

Find References says where a script is used, in the same terms. Under
the module's uses, it shows these:

- **Run by the game, from its 2DAs**: a table's row and column. The
  module's own table opens from it.
- The `[used]` glob that counts the script as used.

## Publish to NWSync

A server's players download its haks and talk table through NWSync.
Before they join, the game fetches them from a web server that nwserver
names (`-nwsyncurl ADDRESS`). **Build › Publish to NWSync** writes into a
folder what that web server serves, as neverwinter.nim's
`nwn_nwsync_write` does. The manifest is the same, byte for byte. The
window has these choices:

- **What goes in:** the module's haks and its talk table go in. If
  several haks have a copy of one resource, the copy of the first-listed
  hak goes in. Scripts' source and debug files and area comments are
  left out, because players do not need them. Moonglow refuses files
  over 15 MB, as `nwn_nwsync_write` refuses them.
- **With the module itself:** this choice adds the module's own
  resources, under the haks' resources, with a name and a description
  that players see. Use it for a single-player module that players
  download whole. Do not use it for a persistent world.
- **Group ID:** this is for servers that share one repository.
- **Latest:** **Make it the latest (what nwserver serves unless told a
  hash)** points the repository's `latest` at the new manifest. nwserver
  serves `latest` unless it is given `-nwsynchash`.
- **Origins:** **Write an origins file** (`mg nwsync --write-origins`,
  as `nwn_nwsync_write --write-origins`) writes `manifests/HASH.origin`
  beside the manifest. The file names each hak that a resource came
  from, with the resources that the hak gave. It also names the talk
  table's file, and the module when the module itself is published. The
  game reads none of it. Moonglow reads it if your team reads the
  module's haks from NWSync ([below](#nwsync-content-instead-of-haks)).
  Moonglow then knows which of the module's haks the manifest holds. For
  a test, Moonglow writes each of these haks with exactly its resources.
  The file names each hak by its file name alone (`Erf:pw_parts.hak`).
  `nwn_nwsync_write` writes the whole path that it was given. Thus the
  folders of your computer stay off the web server. Upload sends the
  origins file with the manifests. If you publish a manifest again with
  an origins file, it is the same manifest (the same hash). Moonglow
  asks for its origins file at the next Sync, even if it kept the
  manifest before.
- **Compression:** Moonglow compresses the data files with zstd at
  level 3, as `nwn_nwsync_write` compresses them. It uses the reference
  library, which is built into Moonglow, so you have nothing to install.
  `mg nwsync --level` takes another level, from 1 (fastest) to 22
  (smallest). The game reads every level. These are measurements on the
  game's own `potsc_resources.hak` (110 MB), on a lightly loaded
  machine:
  - level 1: 52.1 MB in 0.4 s;
  - level 3: 47.3 MB in 0.5 s (`nwn_nwsync_write`: 47.4 MB in 0.6 s);
  - level 9: 45.5 MB in 1.0 s;
  - level 15: 44.5 MB in 3.6 s;
  - level 19: 42.2 MB in 10 s;
  - level 22: 42.2 MB in 18 s.

  A level above 19 saves little more.

When you publish again, Moonglow writes only the changed files.
Publishing runs as the other [long work](#long-work) does. Its
**Cancel** stops before the next file, and writes no manifest. `latest`
then stays as it was. The data files written until then stay, for the
next publish to find. When publishing is done, the window shows the
manifest's hash. **Copy** copies the hash, for `-nwsynchash`. Send the
folder to the web server, by hand or with **Upload** (below). Above the
choices, the window asks for the **Repository folder** (**Browse…**).
Its foot has **Publish** (the main button), **Remove Unused Data**, and
**Upload**. **Upload** is grayed until an upload command is set. The ×
on the window's title row closes the window. Escape closes it too.
`mg nwsync` does the same from the command line.

Keep the server's module loaded when nobody is on the server. To do
this, set `reload-when-empty = false` under `[server]` in the server's
`settings.tml`. In Server Options, this is **Reload Module When Empty**,
set to off. The game's server (89.8193.37) reloads the module when its
last player leaves. The server offers the reloaded module without its
NWSync manifest. A player leaves the server to download, because the
game disconnects for it. If nobody else was on the server, the player
who joins again finds the haks missing and is turned away.

**Remove Unused Data** tidies the folder, as neverwinter.nim's
`nwn_nwsync_prune` does. It removes these:

- the data files that no manifest in the folder names, when they are
  more than two weeks old. A publish that is under way, or one that you
  canceled a moment ago, keeps its own data files.
- the folders that these files leave empty;
- the `.json` of a manifest that is gone.

Publishing never removes a manifest, because a server may still name an
older one with `-nwsynchash`. First, delete the manifests that you no
longer serve (`manifests/HASH` and `manifests/HASH.json`). Then Remove
Unused Data removes their data. If it finds a problem that it cannot
mend, it says so in the window and in the log:

- `latest` names a manifest that is not there;
- a manifest has no `.json`;
- a data file that a manifest needs is missing. Publish that module
  again.

**Cancel** stops it before the next data file. The window and the log
say how many files it had removed until then. The rest stay for the
next time. `mg nwsync-prune` does the same from the command line.

### Uploading to the web server

**Upload** sends the folder to the web server that serves it, with a
command of your own. Use the tool that you already reach that server
with, and that tool's own login: an SSH key, a cloud tool's profile, or
a saved WinSCP session. Moonglow keeps no password, and it talks to no
server itself. This is because each host is reached in a different way (SSH,
an S3 bucket, a web host's FTP, or a git push to GitLab Pages, as
nwn.wiki's free hosting page lists them), and your tools already know
how.

Set the command in **Options › Folders** (**NWSync upload command**).
For a team, set it in the project's `moonglow.toml`:

```toml
[nwsync]
upload = "rsync -a {part} builder@nwsync.example.org:/srv/nwsync/"
```

You can also write it as `{ run = "…", windows = "…", unix = "…", input = true }`,
as a [project's command](03-modules.md#the-projects-commands) is
written. A builder's own `.moonglow/user.toml` can have a command too.
That command wins over the team's command. The project's command wins
over the command in Options. The window says which command it uses, and
where that command was set.

**The command runs once for each part of the folder, in turn:** first
the data (`data`), then the manifests (`manifests`), then `latest`.
Each part runs only after the part before it ended without an error
(exit code 0). In the command, `{part}` is the part's name, and
`{folder}` is the folder. Moonglow quotes the folder where its path
needs quotes. The command runs in the folder, so `{part}` alone names
what to send. If a part fails, the upload stops there. The parts after
it are not sent, and the log says what was sent. If the folder does not
have a part (no `latest` yet), Moonglow leaves that part out. If
`latest` names a manifest that the folder does not have, Moonglow stops
the upload before it sends anything.

The order is the reason why the command runs in parts. The web server
is read while you send to it. nwserver reads `latest` when it starts
(unless it is given `-nwsynchash`). A player's game fetches the manifest
that it is told of, and then the data that the manifest names. If a
manifest is on the server before its data, or `latest` is there before
its manifest, a player who joins meanwhile fails. `nwn_nwsync_write`
writes the folder in that order: the data, then the manifest, then
`latest`. But one command over the whole folder does not keep this
order. rsync sends its files in the order of their names, so `latest`
goes before `manifests/`.

Some commands follow, each for its tool's own login:

| Server | Command |
| --- | --- |
| A server that you reach by SSH (rsync sends only what changed) | `rsync -a {part} builder@host:/srv/nwsync/` |
| The same, without rsync (scp sends every file each time) | `scp -r {part} builder@host:/srv/nwsync/` |
| The same from Windows, with a site saved in WinSCP | `winscp.com /command "open mysite" "put {part} /srv/nwsync/" "exit"` |
| An S3 bucket (the AWS command line) | `aws s3 sync {folder} s3://bucket/nwsync --exclude "*" --include "{part}/*" --include "{part}"` |
| A bucket or host that rclone knows | `rclone copy {folder} remote:nwsync --include "/{part}/**" --include "/{part}"` |
| A folder on this computer, or a share (Linux, macOS) | `cp -R {part} /srv/nwsync/` |
| A network share from Windows | `if {part}==latest (copy /Y latest \\server\nwsync\) else (robocopy {part} \\server\nwsync\{part} /E & if errorlevel 8 (exit 1) else (exit 0))` (robocopy's exit codes below 8 mean that it is done) |

rsync, rclone, and `aws s3 sync` send only the files that are not on the
server yet. Thus they do not send again the data of a manifest that is
already there.

A script of your own gets these environment variables:
`MOONGLOW_NWSYNC_FOLDER` (the folder), `MOONGLOW_NWSYNC_PART` (the
part), `MOONGLOW_MG` (the `mg` that came with Moonglow), and, in a
project, `MOONGLOW_PROJECT`. **Upload after publishing and after
removing unused data** runs the command at the end of each, but not
after a Cancel or an error. After **Remove Unused Data**, it sends the
manifests before the data. It does not send `latest`, which is as it
was. This is because a command that removes on the server what the folder no
longer has (`rsync -a --delete {part} …`) removes a manifest before the
data that the manifest names. If the command does not remove such
files, what a prune removed stays on the server until you remove it
there.

The command runs as a project's command does: as a job. Its output
shows under its name as it comes, and in the log. The job has
**Cancel**, which stops the command and sends nothing after it. **Show
Output** opens **Command Output** on all that the command said (also
File › Project › Command Output). **Last upload** says how the command
ended. With `input = true` (in Options: **It reads what I type**), a
line under its output gives the command what you type. If a program
asks on the terminal itself (for example, ssh asks for a password), you
cannot answer it from Moonglow. Give it a key or an agent. A command
from the project's files is a program that you did not choose. Thus
Moonglow [asks about it](03-modules.md#the-projects-commands) before it
first runs, and whenever its text changes. Moonglow keeps what you
allowed in its own settings.

`mg nwsync MODULE FOLDER --upload` uploads after publishing, with the
project's command, or with a command that you give
(`--upload "COMMAND"`). `mg nwsync-prune FOLDER --upload "COMMAND"`
uploads after a prune. In `mg`, the command's output goes to standard
error, and the command reads the terminal. Thus it can ask you for a
password.

## NWSync content instead of haks

A persistent world whose players download its haks through NWSync can
be opened without the hak files. Moonglow reads the haks' content from
the same NWSync server. Name the server in the project file. In a nasher
project or a module folder, the project file is `moonglow.toml`. For a
module kept in one file, it is the file named for the module, beside it:
`krezk.moonglow.toml` beside `krezk.mod`.

```toml
[nwsync]
source = "https://nwsync.example.org"   # as nwserver's -nwsyncurl
manifest = "latest"                     # or a manifest's SHA-1, to stay on it
```

**A repository folder** on this computer or on a shared drive can be the
source too, with no web server. This is the folder that Publish to
NWSync or `mg nwsync` writes: `latest`, `manifests/`, `data/sha1/…`.
Give the folder in one of these ways:

- `source = "file:///srv/nwsync"`. On Windows, give its drive:
  `"file:///D:/nwsync"`.
- A whole path (`"/srv/nwsync"`, `"D:\\nwsync"`).
- A path from the project's folder that starts with `./` or `../`
  (`"../nwsync"`). For a module kept in one file, the path starts from
  the `.mod`'s folder.

Moonglow takes a name alone (`"nwsync"`) for a server's name that lacks
its `https://`, and says so. Sync reads the folder in place, without a
server. It copies the manifest, and the data that is not here, into
Moonglow's cache. It checks each against its SHA-1, as it does when it
downloads them from a server. The module then opens from the cache,
whatever becomes of the folder (a drive taken away, or the repository
pruned or published again). A clean-up of either never takes what the
other holds. The cost is the space of the copy. If the folder is not
there, Moonglow uses the manifest here, and the log says so.

When the module opens, Moonglow puts the server's manifest into the game
data as one layer, where the game puts it: above the haks, and below the
`development` folder and other loose files. Moonglow reads each
resource from **the game's own NWSync storage** if the storage has it.
This storage is `nwsync` in the game's user folder: what the game
downloaded to join the server. Otherwise, Moonglow reads the resource from
**Moonglow's cache**. Moonglow only reads the game's storage, and never
writes to it. This is because the game checks the storage at start-up, and
it downloads everything again if anything else changed it. Moonglow
reads the storage while the game runs, a moment at a time. The custom
talk table comes from the manifest too.

Opening asks no server. The manifest that Moonglow uses is the newest
one here: the one that Moonglow last downloaded from the server, or the
one that the game last downloaded from it, whichever is newer. **Build ›
NWSync Content…** shows which manifest it is. It also shows how many of
the manifest's data files are in the game's storage, how many are in
Moonglow's cache, and how many are not downloaded yet. **Sync** asks the
server for its latest manifest. Then it downloads into the cache what
neither the storage nor the cache has, a few files at a time. It checks
each file against its SHA-1 before it keeps it. It does not download a
file that the manifest says is larger than 256 MiB, and the log says
so. The download runs while
you work. The Status Bar shows it as it shows long work: Sync NWSync
Content, how many data files are done, and a bar. The window has
**Cancel**. To stop a Sync, open the window again from the Build menu or
from Quick Open. What was downloaded stays, so the next Sync continues
from there. When the download is done, Moonglow puts the layer in again.
If the server cannot be reached, Moonglow uses the newest manifest here,
and the log says so. If a resource of the manifest is not downloaded
yet, Moonglow cannot read it, and the log says so. Sync first.

**Haks:** the game loads no hak files for a server that has a manifest,
because the manifest holds the haks' content. Thus, if a hak of the
module's list is not on disk, Moonglow does not report it missing. The
server can publish its origins file: `mg nwsync --write-origins` and
`nwn_nwsync_write --write-origins` write `manifests/<sha1>.origin`,
which names each hak and its resources. If the server publishes it,
Moonglow takes from NWSync only the haks that the file names. Moonglow
still reports any other hak. Moonglow also reads the haks that are on
disk, under the manifest, as the game would read them. The exception is
a hak that is newer than the manifest (below).

**Your own files newer than the manifest win.** Consider a hak of the
module's list that is on disk: in your `hak` folder, in the game's, or
in a Workshop item's, as the game finds it. If its file is newer than
the manifest, it is your work in progress. For a manifest read from the
game's storage, the manifest's time is the time when the game registered
it. Otherwise, it is the time when Moonglow's cache kept it. Moonglow reads
such a hak over the manifest, and the load order shows the hak above
the NWSync layer. Every test takes the hak from disk, and does not write
it from the manifest. The custom talk table follows the same rule. If
your project's own talk table (`src/tlk/*.tlk.json`) or the one in
`tlk` is newer, it comes from disk, and its feminine table comes from
disk with it. Moonglow says each such file: in the log, in **Newer on
disk** in the NWSync Content window, in `mg`'s warnings, and in its
server's notes ("hak x on disk is newer than the NWSync manifest: used
over it"). A file older than the manifest stays under it, as in the
game, and Moonglow says nothing. To take a newer manifest's copy again,
sync (the manifest is then newer), or move your file away. This is
Moonglow's rule, not the game's: a player's game reads the manifest over
every hak.

**Turning it off for yourself.** If a team's `moonglow.toml` names the
server, this feature is on for everyone. `source = ""` under `[nwsync]`
in your own `.moonglow/user.toml` turns it off for you. Moonglow then
reads and tests the haks and the talk table from disk, as without a
server. `mg serve`, `mg test`, and `mg watch` take `--no-nwsync` for one
run.

The cache is `nwsync` in Moonglow's cache folder: `~/.cache/moonglow` on
Linux, `%LOCALAPPDATA%\Moonglow\cache` on Windows, and
`~/Library/Caches/Moonglow` on macOS. `[nwsync] cache` in your own
`.moonglow/user.toml` puts the cache in another place. Its layout is the
same as the server's repository for `data/` and `manifests/`. Its `latest/`
is a folder with a file for each server. Each file holds the newest
manifest that its server named when Moonglow last asked. (A repository's
`latest` is one file.)
Moonglow's own folders are beside these:

- `haks/`: the haks written for testing.
- `written/`: which hak is which, for each manifest.
- `used/`: an empty file for each manifest. The file's time is when the
  manifest was last used. Clean Up Cache counts the last use by this
  time.

From the command line, `mg nwsync-status MODULE` says the same as the
window. With `--online`, it asks the server for its latest manifest
first. `mg nwsync-pull MODULE` downloads. With `--sample N`, it
downloads only N data files, to try a server. Both commands take
`--source URL` for a server that the project does not name.

A plugin reads the same state with `mg.nwsync.status()`, since plugin
API 0.11 (see [the plugin API](17-plugin-api.md#mgnwsync)). The state
is the source, the manifest in the game data, the haks that the manifest
holds, your files newer than it, the data not downloaded yet (as the
NWSync Content window last looked), and a Sync under way. The state
never includes the sign-in.

### A private server

Some servers hand out their content only to those who are signed in: for
example, a web server that asks for a token or a password. You sign in
to such a server with a token, sent as `Authorization: Bearer`, or with
a user and a password (`Basic`). Put them in **your own
`.moonglow/user.toml`**. Never put them in the team's `moonglow.toml`:

```toml
[nwsync]
host = "nwsync.example.org"   # the server the sign-in is sent to
token = "…"                   # or: user = "…" and password = "…"
```

`host` names the one server that Moonglow sends the sign-in to. You can
leave it out if the same file names the source (`source = "https://…"`).
The host of the source is then the host. Moonglow never takes `host`
from the team's file. This is because otherwise, a checkout that named
another server would get your token. Moonglow sends the sign-in to that
host alone:

- never with a redirect to another server, or to another port or scheme
  of the same server;
- never over plain `http://`, except to this computer (`localhost`,
  `127.0.0.1`).

If a sign-in is set, Moonglow refuses a source on `http://` to another
computer, and says so, because anyone on the way could read the sign-in.
Moonglow does not read a token, user, password, or host in the team's
`moonglow.toml`. It also does not read them in a `.mod`'s project file
beside the `.mod`, which has no `.moonglow/user.toml`. The log and `mg`
say so, with the file and the line. Take the sign-in out, and have it
replaced on the server, because everyone with the checkout has it.
Moonglow also refuses a user and a password written into the source's
address (`https://user:password@…`). `.moonglow/` stays out of version
control, because Moonglow makes a `.gitignore` of `*` in it. A
`.moonglow/` that you make by hand needs one too, and the log warns if
it has none.

Moonglow never shows the token: not in the log, in a message, in `mg`'s
output, or in its JSON. Build › NWSync Content… says *Signed in with a
token from .moonglow/user.toml*. `mg nwsync-status --online` and
`mg nwsync-pull` say *signed in with a token from .moonglow/user.toml*
(JSON: `"signed_in": "a token"`). If the server refuses the sign-in, the message says that the
  sign-in was refused, or that the server asked for one.

There is no environment variable for the sign-in. This is because a sign-in
is bound to a host that the builder's own file names, and a variable
would follow whatever source a checkout names. On a build machine, write
`.moonglow/user.toml` from the machine's secret before `mg` runs.

### Testing with NWSync content

The game's server reads hak files, not NWSync. The game itself, on a
module of its own, also reads hak files. Thus, when you test the module
(**Test Module**, **Test From Here**, `mg serve`, `mg test`,
`mg watch --serve`), Moonglow first writes the haks that the server
hands out from its manifest into Moonglow's cache. Then it gives them to
the game:

- **Which resources go into which hak.** If the server publishes its
  origins file, each hak that the file names gets exactly the resources
  that the file lists for it. This is the copy of each name that won
  from that hak when the server built the manifest. A hak of the
  module's list that the origins file does not name comes from disk, as
  before. So does a hak on disk that is newer than the manifest (above).
  Moonglow does not write a hak that the origins file names but that the
  module does not list, because the game loads the module's haks alone.
  `mg nwsync-haks --all` writes these haks. If the server publishes no
  origins file, Moonglow spreads the manifest's resources, except talk
  tables, over the module's haks that are **not on disk**. Each resource
  goes into one hak. Each hak stays under the 2 GiB that the game can
  read, because an entry cannot start 2 GiB or more into a hak. If a
  manifest is too big for that many haks, Moonglow gives an error that
  says so. A hak on disk is your file, which perhaps you never
  published. Moonglow never replaces it with a guessed slice of the
  manifest. Moonglow takes the hak from disk, and says so. (Thus, on the
  server, a hak on disk that is listed above a hak written from the
  manifest is read over it. The game data, by contrast, reads the
  manifest over every hak older than the manifest. For an exact copy,
  have the server publish its origins file.) If every hak is on disk,
  Moonglow writes nothing from the manifest.
- **The talk table** comes from the manifest if the manifest has the
  module's talk table (`world.tlk`). It comes over the project's own
  talk table and over the one in `tlk`, as the game data has it, unless
  the one on disk is newer (above). Its feminine table (`worldf.tlk`)
  always comes from the same place as the talk table.
- **Written once.** Moonglow keeps a hak in the cache by what the hak
  holds. It writes the hak in the same way every time: the resources in
  the order of their names, and no build date. Thus the next test writes
  nothing, and a newer manifest writes only the haks that it changed.
  The other haks are the files that are already there. The first time,
  for a persistent world, this is gigabytes, and it takes minutes. The
  window does it as a job, with its progress and **Cancel**. The Status
  Bar shows it as it shows any job. `mg` says how far it is.
- **Not downloaded yet**: if the haks need data that neither the game's
  storage nor the cache has, the test stops before anything is written,
  and it says so. Sync first (or use `mg nwsync-pull`).
- **Where the game finds them.** `mg serve` and `mg test` put the haks
  into their server's own folder, as hard links to the cache's files.
  These files stay while the server runs, whatever a cleanup of the
  cache does. Where the system has no hard links, the haks are links or
  copies. The server's folder has a link to your `development` folder,
  as `test-user` does. Moonglow never writes into the game's NWSync
  storage.
- **If you serve from your own NWN folder.** With
  `mg serve --dir YOUR_NWN_FOLDER --real-user-dir`, the module goes into
  your `modules` folder as `NAME.moonglow.mod`. Your own `NAME.mod` stays
  in place. Moonglow makes symbolic links in your `hak` and `tlk`
  folders where it can. Otherwise it copies the files. A later run
  can update a link. It reuses a regular file with the same bytes.
  If it needs different bytes, it stops and names the file. This
  protects your files even when they look like copies from an earlier
  run. To keep both versions, leave out `--dir` and `--real-user-dir`.

**What Test Module does with your user folder.** Test Module (and Test
From Here) starts the game with a user folder of Moonglow's: `test-user`
in Moonglow's cache folder. Moonglow makes it again from your own user
folder at every test:

- **Everything at the top of your folder but `hak`, `tlk`, and
  `nwn.ini` is linked**: each folder (`localvault`, `saves`, `modules`,
  `logs`...) and each file (`settings.tml`, `nwnplayer.ini`,
  `cdkey.ini`...). Thus the characters, saves, logs, and settings that
  the game writes land in your own folder, as in any Test Module (and as
  in Aurora's). Folders are symbolic links. On Windows, where Moonglow
  cannot make a symbolic link, they are junctions. Files are symbolic
  links on Linux and macOS. On Windows, files are hard links. Where
  Moonglow cannot make a hard link, they are symbolic links. Where it
  cannot make those either, they are copies. This happens on another
  drive when Moonglow also has no right to make links. Moonglow makes a file's link or copy
  again at every test, so a copy follows your file. But what the game
  saves into a copy is not kept.
- **`hak` and `tlk` are folders of `test-user`'s own**. They hold links
  to this module's haks and talk table: those written from the manifest,
  and also those of your own folder that the module lists. If a hak or
  talk table of yours is newer than the manifest (the rule above),
  Moonglow links it from your folder, and does not write it. If a
  project's own talk table is kept as JSON, Moonglow first makes it into
  a `.tlk` in the cache. The game finds a hak in its own folder or in a
  Workshop item itself.
- **`nwn.ini` is a copy** without the `HAK` and `TLK` lines of its
  `[Alias]` section, because the game would look for haks where those
  lines lead. Moonglow makes the copy again at every test, so options
  that the game saves there are not kept.
- **Folders and files that the game creates, and that your folder did
  not have,** stay in `test-user`. They are kept from test to test.

Making `test-user` changes nothing in your own folder. Only what the
game itself writes through the links changes it.

`mg nwsync-haks MODULE` writes the haks and the talk table
  without a test. It says what it
wrote, and how long it took. It has these options:

- `--out DIR` puts the haks in `DIR/hak` and the talk table in `DIR/tlk`, as hard links
  where it can, for a server of your own.
- `--copy` writes copies.
- `--jobs N` sets how many haks it writes at once. The default is 4.

### Cleaning up the cache

**Clean Up Cache…** in the window says what parts of Moonglow's cache no
kept manifest needs: data files, written haks, and older manifests and
their files. When you click **Remove**, it removes them. The Status Bar
shows either step while it runs. **Keep Everything** leaves the cache as
it is. **Cancel** stops either step before the next file. Closing the
module stops it too. The look at what is here, when the window opens,
stops in the same way, and so does a Sync. A stopped clean-up leaves the
cache whole. It removes the manifests that it does not keep before their
haks and data. Thus every manifest still in the cache has all that it
had, and what was left goes with the next clean-up. The window and the
log say what it removed until then. A stopped look for what would go
offers nothing to remove.

These are kept:

- the module's manifest, and the pinned one;
- the newest manifest that each server named;
- the three manifests last used. `[nwsync] keep` in the project file
  changes the number.

What changed in the last hour stays, whatever it is, because a download
may be under way. If a kept manifest's resources cannot be read here,
Moonglow removes no data file. `mg nwsync-cache-prune [MODULE]` does
the same (`--dry-run` to see first, `--keep N`, `--min-age HOURS`). It is
not `mg nwsync-prune`, which tidies a server's repository. Moonglow
never touches the game's NWSync storage.

## Long work

These commands run in the background: Compile All Scripts, Compile
Models, Build Module (its Build button), Verify Module, the Round-Trip
Check, Publish to NWSync, Find Instance, Find and Replace Text, and the
Hak Pak Conflict Analysis. A small window names the work and shows how
far it is. The window has **Cancel** in its footer. **Escape** cancels
the work too. The words that say how far it is (`40 of 312`) are under
the bar. The right of the Status Bar also shows the work's name and a
bar. Until the work is done, the rest of the window takes no input, so
nothing changes under the work. Then what the work made (for example,
compiled scripts) goes in as one step, which Undo takes back. If you
cancel the work, it changes nothing. The build before saving (Options ›
General) and the compile before a test run wait instead, because saving
and testing need their result. A module dropped on the window, Open,
Close, and the window's close button wait too. The log says that the
work is still running. You can use them again when the work is done or
canceled.

## Verify Module

Verify needs the game data, even for a plugin's checks. If the game
couldn't be loaded, Verify opens the Log to explain. Check the game folder
in **Tools › Options › Folders**.

**Build › Verify Module** (or **Verify** at the right end of the Top
Bar) writes to the log what is missing and what is wrong with the
module's custom content, as errors and warnings. Its errors and warnings
also go to **Problems** in the Bottom Dock, under a **Verify Module**
heading. Each finding has its resource as its place. Enter, a
double-click, or the link goes there. If Verify offers a fix, the fix
button is beside the finding. Problems comes to the front when Verify
found anything. You can leave some of the check out (for example, a
hak's tileset errors that you are not going to fix). To do this, uncheck
its group, or one of its checks, in **Options › Verify**. Or name the
hak, the tileset, a glob of haks, or a glob of resources there. The project file's
`[verify] skip` leaves things out for the whole team, together with
your Options. The summary line says what was left out, not checked. It
gives each thing with the count of resources that it left out and where
it was given (`ashto_*.mdl (36 resources, from the project and
Options)`). If a thing leaves nothing out, or if Verify cannot read a word of the
project file, the log gives a warning. Verify writes no file of its own. If it found anything, its
summary line says that the findings are in Problems. There, a
right-click copies or saves them (the heading's **Save These Findings
As…**). To see only some findings, use the filter at the top of
Problems (see [Filter the findings](02-main-window.md#filter-the-findings)). **Clear Log**, on the log's tab bar (or View › Clear Log),
empties the log before a second run.

A [project](03-modules.md)'s compiled scripts are build output, so its
tree holds its scripts as sources. Verify first compiles, in memory, the
scripts that the project's build compiles. Thus a source that compiles
satisfies a script reference. If a source does not compile, Verify says
that the script is not compiled (an error). Verify writes nothing.

**Fixes.** If the right change for a problem is plain, the problem has a
button beside it in the log, and beside the finding in Problems. The
button's words are the fix itself. In Problems, **Fix All (n)** stands
beside the first of several findings of one check. When the fix is
made, a check mark, **Fixed**, takes the button's place. The fixes are
these:

- **Retag the other as …**, for a tag that the project wants unique.
- **Move the variables to the GIT**, for an area's variables in its ARE.
- **Remove the variable**, for a variable that only the scripts set, but
  that is kept in a file (`var-runtime`).
- **Take the transform off**, for a static placeable's visual transform,
  which the game does not draw (`static-transform`). To have the
  placeable drawn transformed, uncheck Static in its Properties instead.
- Whatever a plugin's check offers.

Nothing changes until you click the button. Then the change goes in as
one step, which **Undo** takes back, and the button says **Fixed**. The
module has changed, so Verify Module's heading in Problems then says
"Changed since the check: not counted". Verify works out a fix when it
runs, on the module as it was then. What the fix would change can
change after that: by hand, or by another fix that did more than set
fields and take items out. If it has changed, the log says so, and if
you run Verify again, it offers the fix again. Fixes that take items
out follow one another. For example, if you remove two variables of one
object, the second fix removes its variable from where it is after the
first is removed. Verify offers only the last run's fixes. Clear Log
takes them away with the lines, in Problems too. The findings stay in
Problems, without their buttons.

**Missing resources** are things that something names, but that exist
nowhere.
- **Errors:** scripts, conversations, and areas that areas, placed
  objects, conversations, or the module name. Scripts that were never
  compiled are errors too.
- **Warnings:**
  - what a blueprint names, which matters only when something places the
    blueprint;
  - sounds and portraits. A sound kept only as `.bmu` is missing too,
    and the finding says so (`only mg_snd.bmu is there, which the game does not look
    for`). The game looks for these sounds only as `.wav`: a placed
    sound's sound, a sound blueprint's sound, and a sound that
    `PlaySound` plays. This was read in the game. A conversation line's
    sound is taken to be looked for in the same way, but this was not
    read.

Errors come first in the log, then warnings. Objects placed from a
blueprint that the module no longer has come last. Each such blueprint
has one line, with how many objects are placed from it, and in which
areas. These objects are not a fault. A placed object holds all that it
needs, and it works in the game. Many modules have such objects,
BioWare's modules too. Only two things need the blueprint: placing more
of it, and Update Instances.

**Custom content** covers the module, the haks in your `hak` folder, and
`override` and `development`. Each problem names the hak or folder, the
file, and the row, column, section, or object at fault. Most of these
problems crash Aurora with an access violation that names nothing:

| Problem | Where it shows |
| --- | --- |
| A tileset whose `[TILES]` or `[GROUPS]` count is below its number of sections (`set-count`, an error). A tileset whose count of tiles, groups, terrains, crossers, or rules is past its last section (a warning). Such a count can be a count that is no count (`Count=1869573190`). `set-hole` names the holes that it calls for. A tileset whose terrain, crosser, or rule sections run past its count (a warning). | Aurora shows "Range Check Error" when it opens an area. For the others, the game reads up to the count, and no further. |
| A tileset whose lines end in a bare LF instead of CRLF (an editor on Linux or macOS can save it so). A tileset with a line of more than 255 characters. | The game's server never finishes loading a module that uses it in these cases: a file all in LF, a file with more than 256 bytes after its last CRLF, or a file with a line longer than 255 characters (however the line ends; the error names the line). If only some of its lines are in LF in other places (a warning, which names the first), the server reads them as CRLF lines. |
| A hole in a tileset: a `[TILEn]` section that its count calls for, but that is missing, or a tile without `Model=`. A missing terrain, crosser, or rule section is a hole too. | The game draws the tile as nothing, with no walkmesh, and reads the rest. Moonglow does the same, and an area's problems name the holes that the area uses. |
| A tile whose model is missing | Aurora crashes when it paints the tile. |
| A group whose first tile is `-1`, or is shared with another group, or that names a tile that does not exist | The group does not paint, or Aurora crashes. |
| A tileset door type that is not a row of `doortypes.2da` | The door has no appearance. |
| A material (`.mtr`) that names a texture longer than 16 characters | Aurora shows "Pure virtual function called". |
| A material (`.mtr`, the one that the load order gives the game) that names a texture (`texture0` to `texture5`, not `null`) that no layer holds as a `.dds`, `.tga`, or `.plt` (`mtr-texture`). This is an error for `texture0`, its color. It is a warning for a map in another slot. | The game draws the material untextured, or without that normal, specular, or other map. |
| A custom `.dds` of one luminance channel (a standard header, uncompressed, one gray channel; `dds-luminance`, a warning) that the game takes for the texture. This is so when no `.plt` of its name is in the load order (a creature's or an item's colored part is drawn from the PLT instead), and no `.tga` of a higher folder is drawn in its place. | The game draws it in the wrong colors: a gray of 60 comes out blue, 128 comes out dark red, and 0 and 255 come out black. Moonglow draws it gray. Save it as a DXT1 `.dds` or a true-color `.tga`. |
| An item that names no model (`item-model`, a warning). The item is an item blueprint, an item that a blueprint's or an area's placed creature holds or wears, or an item lying in an area. A blueprint's entries name the item's blueprint, and a placed creature's entries are the items. None of the item's models is in the load order (`ItemClass` and its part number, a cloak's model, or a composite's three pieces), and its base item's `DefaultModel` is empty or missing too. An armor is the body's, and Verify does not look at it. The finding names the creature where there is one, or the area for an item lying in it. | The game cannot make the item. The area of a creature that holds or wears it never finishes loading. The client stays on the loading screen, and its log says "CreateItem: Model … nor the default model could be loaded". |
| A shader program that does not compile: a program that a material names (`customshaderVS`, `customshaderFS`), one of the haks' `.shd` programs, or a stock program that a hak's copy of a stock include (`inc_lighting`) breaks. The finding names the file and the line, with the shader compiler's message, and lists the programs that it breaks. A program whose includes loop, or add up to more than 8 MB of text (a file included again and again), is named in the same way, at the include. Verify compiles the programs as the game's players have them: at the game's highest settings, then at Performance and Low shader quality, with enhanced lighting off, for an opaque material, and with 3 lights. A program that fails only at one of these is named with it (`fs_water (fragment, at Low shader quality)`). Moonglow keeps the programs that compiled in its cache folder, so the next Verify compiles only what changed. | The game draws the meshes that use it in magenta. |
| A 2DA row with more cells than columns (two rows run together) | Aurora shows its access violation. The game drops the cells. |
| `baseitems.2da` over 256 rows, `lightcolor.2da` over 32 rows | Aurora fails. The game is fine. |
| A 2DA string reference past the end of its talk table. This includes the item property tables, and the `Name` of the tables that they name. | "Bad Strref" |
| A hak's 2DA row that names a row of another table that is not there, or is blank (a padding row). Examples are a feat's required feat, a spell's feat, a race's appearance, a package's class, an appearance's footsteps, and an item property's cost table. Verify checks some sixty columns of twelve tables, the feat, skill, and spell lists that a class, a race, or a package names, and a class's requirements, each by its kind: a feat, a skill, a race, or a class. A row that names a table that is not there is said too (a class's feat list, bonus feats, spells, or saves table, or an item property's subtypes). If the hak keeps a cell as the game has it, and the cell is wrong in the game's own table too, the fault is the game's, and Verify does not say it (seven appearances name footstep 30 of 18). | The feat, spell, or class is missing or wrong in the game (a warning). |
| A class's spells, where `classes.2da`, `packages.2da`, `spells.2da`, `domains.2da`, or a package's spell table is the module's or a hak's (`2da-spells`). Verify says a spellcasting class's `SpellTableColumn` that names a column that `spells.2da` does not have. It also says a spell that a package's `SpellPref2DA` table prefers, but that its class cannot learn: the spell has no level in the class's column of `spells.2da`, and, for a class that picks domains, no domain grants it. A table of the game's whose package's class can no longer learn some of its spells (because a hak's `spells.2da` took them from the class) is said once, with how many. A fault that the game's own tables have too is the game's, and Verify does not say it. | The class has no spells. An NPC that the package levels up passes over the spell (a warning). |
| A custom talk table that the module names, but that is not in its haks, the module, or the `tlk` folder. This includes a talk table named with `.tlk`, or, on Linux, named in a different case from the file. | The game does not load the module. |
| A hak's 2DA that hides another hak's longer copy | The rows past it are lost. Is it an older copy? |
| A creature, placeable, door, or item that names a 2DA row that does not exist, or whose model is missing | Aurora's area view crashes on it. In the game, it has no appearance, or the game crashes (a creature with a class that does not exist). |
| A waypoint whose Appearance is a `waypoint.2da` row with no flag model (a warning) | The area view draws no flag for it. The game draws no waypoint. |
| A creature, placeable, door, or encounter of the PC faction. A creature, placeable, or door with no faction, which the game reads as the PC faction (a warning). This does not include a trigger, because Aurora gives a trigger faction 0 when its blueprint has none. | The PC faction is the players' alone. The game puts such a creature in Hostile, and creatures regard the others as they regard players. |
| A static placeable whose file has a visual transform (a warning) | The game client draws a static placeable without the transform, merged into the area's tiles. To have it scaled, tilted, or moved, uncheck Static. |
| A static placeable, placed or a blueprint, with a tint's variable (`tdod_tint`, `tdod_tint_<mtr>`: a warning, `static-tint`) | The game client draws it as it was made, without the tint. To have it tinted, uncheck Static. |
| A placeable, placed or a blueprint, whose shader parameters store a `tdodTint` for a material that its tint's variables also tint (a warning, `tint-stored`) | The Domains of Dread's script sets the variables' tint over the stored one as the module loads, so the stored tint is never seen. Take one of the two out. |
| A placeable, placed or a blueprint, whose Appearance is past row 65535 (an error, `appearance-range`) | The game carries an object's placeables.2da row as a 16-bit number. It draws row 65536 as row 0, and row 65537 as row 1: another model, and it says nothing. |
| An area with variables in its ARE (as Moonglow wrote them before 1.34.3) | The game reads an area's variables from its GIT, so a script reads 0 for them. Opening the area's Variables moves them, and so does the fix. |
| A tile whose model draws a `replace_tex` texture, and whose `Tile_ReplaceTex` is 0 or past `replacetexture.2da` (an error, `tile-replace`) | The game crashes when it loads the area. Choose a row in Tile Properties' Replacement texture. |
| Neighboring tiles of an area that do not fit together. This is a corner whose terrain or height one tile has and its neighbor does not have, or an edge whose crosser (a road, a stream) one tile has and its neighbor does not have. An area can have these if it was written by hand, by a script, by a plugin's `area:set_tile`, by the tiles palette's Exact Tile, or by another tool (a warning, `tile-seam`, which names the tile, its neighbor, and what each has). What a tileset's own group makes is the tileset's, and Verify does not say it: the group's tiles that disagree with each other (ttu01's two-tile group), and, on the group's outside, a corner that they disagree about, or a crosser that no tile outside groups has. A tile that the tileset lacks, or a hole in it, is for the area's problems to name. | The ground of the two tiles does not meet (a step, a gap, a terrain cut off), or a road or a stream stops at the edge. Painting, in Aurora and in Moonglow, chooses tiles that fit, so it does not make such a seam where the tileset has such tiles. Paint the corner or the crosser again (painting chooses tiles that fit), or choose such tiles. The game loads the area as it is. Of the game's own 1,462 areas, two ship areas of Tyrants of the Moonsea have eight seams (the plain deck beside a gangplank, where the tileset has the same deck with one). Darkness over Daggerford has one seam (a sandbank that ends at a cliff). |
| An area's music or ambient sound, or a placed sound's or a sound blueprint's sound, of which the game plays nothing (a warning, `sound-silent`, in the Objects group). For an area, Verify checks a `MusicDay`, `MusicNight`, or `MusicBattle` row of `ambientmusic.2da`, and an `AmbientSndDay` or `AmbientSndNight` row of `ambientsound.2da` (the table that the module's haks give, over the game's). It says the row if its `Resource` is found nowhere. It also says it if the file is of a type that the game does not look for there (music only as `.wav`), if the file holds what the game does not play there (a WAVE as music, MP3 under `.wav` as an ambient sound, or a WAVE under `.bmu` as an ambient sound), or if the file is no sound at all (neither WAVE nor MP3). It also says a row past the table's end. For a placed sound object or a sound blueprint, Verify checks each sound of its list. It says MP3 under `.wav` without the `BMU V1.0` header (bare, tagged, or inside a WAVE), no sound at all, and, where the sound is positional, a stereo WAVE. A sound found nowhere, or only as `.bmu`, is a missing reference (above). Each finding names the area or the blueprint, the field and the row, or the sound: `Music mg_track.bmu is a WAVE, which the game does not play as music (it must hold MP3)`, `Sound mg_wind.wav is stereo, which the game does not play from a positional sound (make it mono, or the sound area-wide)`. Verify also says a `Resource` longer than 16 characters (`Music mus_wc_ruralguitar is a name longer than 16 characters, which the game does not find`). This was read for music. An ambient row's `Resource` is held to the same limit on names. Row 0 and a blank `Resource` are no music, and Verify says nothing of them. It says nothing of the stingers (`Stinger1` to `Stinger3`), or of stereo MP3, which was not seen to play or not play in the game. Of the game's own content, Verify says three things, each silent in the game as read there: `ambientsound.2da` row 200 (`al_mus_throne2.wav`, MP3 under `.wav`); Wyvern Crown of Cormyr's music row 83 (`mus_wc_ruralguitar`, where the same track as `mus_wc_ruralg` plays); and the positional blueprints `lavalakeloop` and `sludgelake`, whose sounds are stereo IMA ADPCM WAVEs. These blueprints are silent as shipped, and are heard when they are made area-wide. Hordes of the Underdark's `q3_area_sanctum` places one of them. A positional sound is silent on a stereo WAVE of any kind (PCM and IMA ADPCM were read), at any distance. All of this was read in the game: battle music as music (started by a script, and not tried in real combat), and placed sounds as `PlaySound`'s sounds. Verify reads each file once in a run, and only its first bytes (a mebibyte at most for a bare MP3), however large the track is. `--skip sound-silent` leaves this check out. | The area loads and plays on in silence, where Moonglow plays the file. Music must be a `.bmu` that holds MP3: with the `BMU V1.0` header or without it, or inside a WAVE whose format is MP3. An ambient sound must be a `.wav` that holds a PCM or ADPCM WAVE, or a `.bmu` that holds MP3. A placed sound must be a `.wav` that holds a WAVE (mono where the sound is positional), or MP3 behind the header ([Area sounds](04-areas.md#area-sounds)). |
| An area whose music delay (its GIT's `MusicDelay`, in milliseconds) is 1 to 99 or -1 to -99 (a warning, `music-delay`, in the Objects group). Moonglow 0.1.0 to 5.6.0 stored a delay typed in Area Properties in this way. | The game waits that many milliseconds, which is no delay to the ear. The warning gives the seconds that were probably meant (`90 s was probably meant`). Set them on Area Properties' Audio page. Verify changes nothing for you. |
| An area transition trigger (`Type` 1) whose corners run clockwise, seen from above. The game neither shows such a trigger under the pointer, nor lets a player click it (a warning, `transition-hidden`, in the Objects group): `its points run clockwise`. Verify also says, as a possibility, a trigger left at another level: none of its corners is within 1 m of the walkable ground under it (each corner's `ZPosition` + `PointZ`). A trigger is left so when the ground is raised or lowered under it, when it is lifted with the blue arrow or with Adjust Location's Z, or when Aurora pasted it: `an area transition left at another level, which the game may neither show under the pointer nor take a click on: none of its points is within 1 m of the ground (the nearest, point 1, is 1.98 m below it by its ZPosition + PointZ)`. The reason for 1 m: nearer than that, whether the game shows the trigger depends on the place, and what decides it is not known. In the game, on flat ground, 0.1 m off hides one. On a slope of Darkness over Daggerford's `c1ar1900_lizard`, one still shows 0.6 m above the ground, and does not show 1 m above it. The game's own transitions 0.23 to 0.31 m off are shown. Verify does not say a corner alone off the ground (the game shows such an outline in part, and takes a click on it). It does not say a corner over no walkable ground, or a generic or trap trigger. Its fix, **Put the outline in order on the ground**, does in one step, which you can undo, what **Redraw Polygon** does on the same corners. It puts the corners counterclockwise in Aurora's order, the trigger at height 0, and each corner 0.025 m above the ground under it. There, the game shows a transition on every ground that it was read on (`mg verify --fix transition-hidden` makes the fix too). Verify says nothing of the game's own modules. `--skip transition-hidden` leaves this check out. | The game draws an area transition only if its corners are counterclockwise, and near enough to the ground under it. If the game does not draw one, a player cannot click it either, so the player never goes through ([Areas](04-areas.md#placing-objects)). |
| A tag that the [project file](03-modules.md#the-project-file-moonglowtoml) says must be unique (`[tags] unique`), on more than one area or placed object. A tag that the project file says must be unique in each area (`unique_in_area`), on more than one object of an area (a warning, `tag-unique`). | `GetObjectByTag` finds only one of them. For example, a start waypoint that was copied and left behind keeps new characters there. Its fix gives the others tags of their own (`TAG_2`, `TAG_3`…). An area keeps its tag. You must check what the scripts look for. |
| An area that the project's [claims table](03-modules.md#protected-areas) says is merged, but that the module no longer has (`claims-merged`). An area whose Tag is not the one that the table records (`claims-tag`). These are errors. | The game keeps players' first visits by an area's ResRef, and their positions by its Tag. Players who were there lose them. |
| The project's [lines for typed text](03-modules.md#text-typed-into-the-talk-table) (`[talk]`) with a tenth or less left (a warning; with none left, an error). Lines of `mg tlk-alloc`'s map inside them. Two builders' parts that share lines. You without a part, where other builders have one (`talk-range`). | Once the lines are used, typed text stays in the file. A key and a typed text, or two builders' texts, are given one line. |
| The project's [palette groupings](03-modules.md#palette-groupings) (`[palette.*]`). A key, a `from` file, or an entry that Verify does not understand (`palette-rules`). A group that no blueprint falls in, of the standard or custom palettes where the group is offered (`palette-group-empty`). Blueprints that a `from` file lists, but that are nowhere (`palette-list-missing`). These are warnings. | The grouping works without what is not understood. An empty group is not shown in the palette. A blueprint listed under another ResRef is not in its group. |
| Where the project hides the game's blueprints (`[palette] stock = "hide"`, [The game's own blueprints](05-blueprints.md#the-games-own-blueprints-stock)): each object of an area that is placed from one of the game's blueprints, with its area and its place there (`stock-blueprint`). The blueprint is the game's when the game's own files give it, and not the module, a hak, or the override. These are warnings. | The palette does not offer that blueprint, but the object stays as it is. Make a blueprint of the module or a hak in its place, and update the object from it. |
| The project's [walkmesh bake](03-modules.md#baked-walkmeshes) (`[bake]`). Its rules or rows file is not right, or the game's table already holds rows of its range (`bake-rules`). A row of the rows file that the module's haks' `placeables.2da` lacks, or has with another model (`bake-row-pending`). A row or a baked model that no placeable of the module uses any longer (`bake-unused`). These are warnings. A rows file that cannot be read is an error. | Until the project's build adds a row, the game has no such row, and it draws nothing for a placeable of it. Moonglow draws it as the build will. When you save, Moonglow offers to tidy rows that no one uses. |
| A tile model with over 10,000 faces | It can crash Aurora when Aurora paints it. |
| A hak over 2 GiB with files that start past that mark | The game cannot read those files, and does not look for them in lower haks: a 2DA reads as empty, and a script does not run. Aurora and nwsync cannot read them either. |

Moonglow reads a hak over 2 GiB as the game does. It lists the files
that start past the mark, but it cannot open them. Move them to another
hak. The [hak editor](03-modules.md#the-hak-editor) reads them where they
lie, so you can extract them, or save the hak without the others.

Verify reports a missing 2DA row as a warning on a blueprint and an
error on a placed object. A waypoint's flag and a part with no model
always get warnings. Other findings keep the severity in the table
above. For example, `appearance-range` is an error even on a blueprint.

Verify skips haks that hide the game's own longer 2DA because haks made
before Enhanced Edition do that routinely. When it matters, Verify
reports an object that names one of the lost rows instead.

Moonglow keeps what Verify finds of each model in a hak (its text's
problems, a tile model's faces) in Moonglow's cache folder, beside the
shader programs that compiled. Thus the next Verify reads only the haks
that changed since then (another time or size). A module with a hundred
haks of models is checked again in a fraction of the time. A new release
of Moonglow reads them all again.

The checks of enabled [plugins](15-plugins.md) run with these checks,
and their findings are listed with the rest. Thus a team's own rules
(naming, required scripts) become part of Verify Module, with the fixes
that they offer.

`mg verify` does the same from a terminal. It can write its results as
JSON for a build pipeline, with `mg --json verify` (see [Command-line
tools](11-command-line.md)). There, each problem carries the id of the
check that found it (`set-model`, `2da-row`…). `mg checks` lists the
checks, and the group that each check is in. `mg verify --skip WHAT`
leaves something out. To leave out several things, separate them with
commas. WHAT can be one of these:

- a group (`references`, `tilesets`, `models`, `2das`, `objects`,
  `module`, `plugins`);
- one check (`set-hole`, or a plugin's check,
  `example.tag-conventions/tag-case`);
- the missing references of one category (`references:creatures`);
- the missing references that only your own content has
  (`references:override`, `references:userpatch`, `references:workshop`,
  or all three as `references:local`): your override folder,
  userpatch.ini's haks, and Workshop items;
- a hak (`tdod_tiles01.hak` or `hak:tdod_tiles01`), or the haks that a
  glob matches (`hak:cep2*`, `hak:cep2_{core,tex}`, `cep2*.hak`). A glob
  matches the whole name of a hak, without `.hak`. It takes the same
  signs as a glob of resources (below), and case is not important;
- the `override` or `development` folder;
- one resource: a tileset (`ttr01.set`, with its tiles' models), a 2DA,
  or a model;
- the resources that a glob matches (`ashto_*.mdl`, `[tz]cn01.set`,
  `c_horse_pack?.mdl`). A glob matches the whole name of a resource,
  with its extension. Thus `*.set` does not match a model. Case is not
  important. `*` matches any letters (also none), and `?` matches one
  letter. `[abc]` matches one of the letters in the brackets, `[a-z]`
  matches one letter in the range, and `[!abc]` matches one letter that
  is not in the brackets. `{a,b}` matches one of the alternatives
  (`{helm,ashto}_*.mdl`). This is the same rule as the project file's
  `[used]`. Only a resource and a hak take a glob. A group, a check, and
  a category of references are named in full. The command refuses a glob
  in such a word, and a glob that it cannot read (`[tz.set`, where the
  `]` is missing).

The project file can also give these things, in `[verify] skip`
([The project file](03-modules.md#the-project-file-moonglowtoml)).
Verify leaves out what the project gives and what `--skip` gives, both.
Verify does not check what is left out. This makes a Verify of a module
with many haks much quicker.

The JSON's `skipped` has an entry for each thing left out. The entry's
`from` says where it was given: `project`, `--skip`, or both (`"from":
["project", "--skip"]`). For a resource and for a glob, the entry's
`matched` lists the resources that it left out (`"ashto_*.mdl":
{"from": ["--skip"], "matched": ["ashto_256.mdl", "ashto_257.mdl"]}`).
Verify finds them among the resources of the module and its custom
content (haks, override, development). The text output has a line for
each thing left out, with the count of resources and where it was given
(`left out\tashto_*.mdl (2 resources, from --skip): not checked`). A glob
of haks has the haks that it left out in `matched`, as `hak:NAME`
(`"hak:cep2*": {"from": ["project"], "matched": ["hak:cep2_core",
"hak:cep2_tex"]}`), and the count of haks in its line. If a
resource, a glob, or a hak leaves nothing out, the command gives a
warning (`nothing_*.mdl (from --skip) leaves nothing out: no resource of
the module or its custom content matches it`). This is on stderr, or in
the JSON's `notes`. It is a warning, not an error, because a team's list
can name content that one module does not have. A word of the project
file that Verify cannot read also gives a warning each time that Verify
runs, with its line, and says that Verify does not leave it out. `mg
verify --timings`
says how long each part of the check took.

A finding's `fix` in the JSON is the fix that the finding offers, as an
edit file that `mg apply` takes. `mg verify --fix CHECK` makes the fixes
of a check's findings, and saves. With `--dry-run`, it only says which
fixes it would make. If there is no such check (it is mistyped, or it is
a plugin's check and the plugin is not given), the command fails. Thus a
pipeline does not read it as nothing to fix.

**Models kept as text.** If a model in a hak, the override, or the
module is text (ASCII, not compiled), Verify reads it as the game would
read it (`mdl-text`). What the game refuses or crashes on is an error:
for example, a point-to-point emitter without its reference node, or a
node without a type or a name. What the game would misread is a
warning: for example, a node without its `endnode`, a second node of a
name whose children hang from the first, more than four bones on a
vertex, or a line of white space among a skin's weights. Such a line is
a vertex that no bone weighs. Compile Models names it too. But
Compile Models' log shows only the first three notes of a model, by line,
so the log can leave this note out. Verify names the first five warnings
of a model. Verify does not
name keywords that the game skips, because old content is full of them.
Each finding names the line. Verify does not read compiled models in
this way.

**Build › Compile Models** compiles the module's own models kept as
text. It compiles each model against its supermodel, from the module,
its haks, or the game. It runs in the background, and as one step to
undo. A model with errors, with no nodes, or whose supermodel is not
found stays as text, and the log says why. The compiler's notes on a
compiled model (three of each) are in the log too. So are the linter's
notes on its text, which Verify Module leaves out: what the game or
nwnmdlcomp does not read, such as `setfillumcolor`, and a name longer
than a resource's name. (The hak editor's Compile Models does the same
for a hak. `mg pack --compile-models` does it for a folder. A nasher
project's Pack does it where its project file asks for it. `mg model
compile` does it for one file.)

## Round-Trip Check

**Build › Round-Trip Check** checks that Moonglow keeps the module as it
is, as `mg roundtrip` does. It works in the background. It saves a copy
of the module as it is in the window (with the unsaved changes too) to
a temporary file. It reads the copy back, and compares every resource
byte for byte. Then it writes every GFF and 2DA again, and compares what
it reads back: the same fields and cells, and also the fields that
Moonglow has no name for. A GFF written twice must come out the same.
The log says how much was compared, and names each resource that came
back different. If a file cannot be read as the type that its name says
(no GFF under a GFF's name), the check keeps it as it is, never writes
it again, and names it too. The check does not touch the module or its
file.

The check does not ask the game or Aurora. The tests do that, on the
game's own modules. The check compares a GFF by its fields, not by its
bytes, because Moonglow lays out a GFF in its own way, as every edit
does. Scripts, models, and the other formats are kept as their bytes,
and the check holds the saved copy to these bytes.

## Test Module

**Build › Test Module** (F9, or **Test Module** at the right end of the
Top Bar, whose arrow has Choose Character) saves the module and starts
the game on it. Your first local character appears at the module's
start location. The game looks for the module by name in the `modules`
folder of your user folder, so the module must be saved there (File ›
Save As). Moonglow starts the game on that same user folder
(`-userdirectory`), with its characters, override, and settings. To test
with another user folder, choose it in Options › Folders, or start
Moonglow with `--user-dir FOLDER` for one run (see
[Options](10-options.md)). If **Minimize Toolset on test module**
(Options › General) is on, Moonglow minimizes its window.

A Steam copy of the game follows **Read Steam Workshop content**
(Options › Folders), so that the test and Moonglow's views show the
same content. If it is off (the default), Moonglow starts the game's
program without Steam's app ID, as Aurora does. The game is then
expected to run without your Workshop items. This was tried here only
with Steam not running. If it is on, Moonglow starts the game through
Steam. If Steam is running, the game then loads the Workshop items that
you subscribe to (for example, their textures and materials over the
game's), as when you start it from Steam. The log says which way each
test started. (Before 5.1.0, a separate option on General started every
test through Steam. Thus a test could show Workshop content that
Moonglow's views left out.)

- **Test Module, Choose Character** (Shift+F9) opens the game's
  character selection for the module instead. Thus you can test with any
  of your characters.
- **Test › Test From Here** (on an area's right-click menu) starts the
  game at the point that you clicked, facing the way the camera looks.
  It uses the module as it is now, without saving it. It writes the
  module to `modules` as `moonglow-test.mod`, and replaces that file
  each time. Thus your module and its start location are left as they
  are.
  **Test › Test From Here, Choose Character**, below it, opens the
  game's character selection first, as Test Module, Choose Character
  does.

Moonglow starts the game as a separate program (`nwmain +TestNewModule`),
as nwn.wiki recommends. This avoids the problems that nwn.wiki lists for
Aurora's F9: lagging combat, AI that overflows its time, and modules
damaged when the game crashes. **Test Module** saves your module before starting
the game. **Test From Here** runs a temporary copy and leaves your
original file untouched.

### Test Module with NWNX

A module whose project uses [NWNX](11-command-line.md#nwnx)
(`[nwnx] use = true` and your `home`, on Linux) cannot be tested by the
game alone. `+TestNewModule` starts the game's own server, and NWNX
never loads into it, so most of the module's scripts would do nothing.
Test Module serves the module instead on a private `nwserver` with
NWNX. The server is in a folder of Moonglow's cache (`test-server`,
never your NWN folder). The folder has the module, its haks and talk
table, and your `development` folder linked, as `mg serve` has them
without `--no-development`. **The game, on the module** in Options ›
Test Module does this for such a project. With **A command of my own**,
your command runs instead ([below](#a-command-of-your-own)), and
Moonglow starts no server of its own. When the server says that the
module is loaded, the game starts on your user folder and joins the
server (`+connect 127.0.0.1:PORT +password …`). It comes to the game's
character list, with your own characters on it. The Log follows the
server: its preparing, its start, the module loaded, the game joining,
what NWNX says, and the module's log lines. The status bar says how far
it is. The checks before the start are those of `mg serve`. If one
finds an error, the Log says it, and Moonglow starts nothing.

**Quick start.** If **Join with a chosen character** is ticked in
[Options › Test Module](10-options.md#test-module), the game joins with
the project's chosen character instead. This is one of your local
vault's characters, or a `.bic` file of your own, kept for that project
(the one chosen last). Moonglow puts it alone in the server's vault
(`-servervault 1`, a copy: Moonglow only reads your file). Thus the
character list shows it alone. One confirmation remains: you still
choose it once on that list, because the game has no way past it. If no
character is chosen, or its file is gone, the game shows your own
characters, and the Log says why.

When the game ends, Moonglow tells the server to `exit`. Moonglow only
ever stops the server and the game that this test started. While they
run, the status bar shows the test as a job, and Moonglow refuses
another test. Close the game, or choose **Build › Stop Test Server**
(offered while the local server runs), which stops the server and the
game. Then test again. (Moonglow does not stop there a server that your
own command started. The next test, or closing Moonglow, stops it.)
Closing Moonglow stops them too. On Linux, they end with Moonglow,
however Moonglow ends. On Windows and macOS, the game alone tests such
a module, as any other module, and the Log says once that NWNX runs only
on Linux servers.

A test first looks for a game that is already running. Test Module
looks before it saves. This is because the test would write the module
under a game that has it open, and the game then says that the module
is damaged. While the game that Moonglow started for the last test
runs, a test asks you to close that game first. A test does the same
for a game that Moonglow did not start (one that you started, or one
left from an earlier session), if that game was started on the same
module (`+TestNewModule moonglow-test`, as a test starts it). If another
game is running, the log names it as a warning, and the test continues.
Close that game first if it has the module open. On Windows, Moonglow
cannot see what a game was started on, so every game that runs is a
warning. Moonglow never closes a game for you.

### A command of your own

A persistent world is often tested on its own server. This can be a
server with NWNX, a database, or settings in its environment, or a
server that runs in WSL on Windows. In **Options › Test Module**, you
can make Test Module (and Test From Here) run your own command in place
of the game. Choose **A command of my own**, and type the command as you
would in a terminal. Test Module saves the module first. Test From Here
writes a temporary copy. Moonglow then runs the command in
the module's folder, with the system's shell (`sh -c` on Linux and macOS, `cmd` on Windows). In the
command, `{module_path}` is the module's file or folder. For a nasher
project, it is the packed module. For Test From Here, it is
`moonglow-test.mod`. `{module_name}` is the module's name. Moonglow
fills them in as they are, so put quotes around them where they can
have spaces. The module's path is also in the `MOONGLOW_MODULE`
environment variable.

```text
wsl.exe -d Ubuntu -- bash -lc "~/start-nwnx-server.sh '{module_path}'"
bash -lc "~/nwn/server start '{module_name}'"
```

The window continues to work while the command runs. What the command
prints comes into the log as it comes. What it writes to its error
output comes in as warnings. The log says how the command ended. The
command runs until it ends, until the next test of either kind (your
command again, or the game's), or until Moonglow closes. The next test
stops the command first, and what the command started, so that its
server lets go of the port. Closing Moonglow stops it too. If the
command ends and leaves programs running (for example a server that it
starts in the background), the log says so. The next test, or closing
Moonglow, stops these programs too. On Windows, Moonglow cannot find
these programs after the command ends, and it leaves them.

With **Then start the game, joining the server**, Moonglow then waits
for a server to answer at **Server address**. The address is
`127.0.0.1:5121`, the game's own port on this machine, unless you type
another. Moonglow asks the server as the game's server list does, for
up to two minutes. Then it starts the game connected to the server
(`+connect`, and `+password` with the **Player password** that you
give), as it joins Test Module's own
[local server](#test-module-with-nwnx). The game shows the server's
character list. If no server answers in time, the log says so, and
Moonglow starts no game. A server in WSL answers at `127.0.0.1` only if
WSL passes UDP through to Windows (its mirrored networking mode).
Otherwise, give the address that WSL's own network has.

A server started by a command of your own can answer before a module
loads. Moonglow cannot read that server's log. When Moonglow starts
the server itself, it checks that the module loaded. On Linux it reads
the server's console. On Windows it reads the new log and asks the
server for the name of the running module.

`mg serve` runs a module in the game's dedicated server from a terminal.
`mg test` runs a module's test scripts there, and reports what they
assert. See [Command-line tools](11-command-line.md).

## Reloading haks and 2DAs

While you work on custom content in another program, Moonglow picks up
these changes without a restart:
- a hak that is rewritten;
- 2DAs, models, textures, and talk tables that are added, changed, or
  removed in `override` or `development`;
- the module's custom talk table.

Moonglow looks a moment after the system says that one of them changed.
Where the system cannot say, Moonglow looks every few seconds. The option
**Reload haks, override and development when they change**, in Options ›
Folders, turns this looking on and off. It is on by default. Moonglow also looks when you choose
**Tools › Reload Resources**. Palettes, previews, and open areas are
drawn again from the new files, and the camera stays where it was. The
log says what was reloaded. Moonglow reads an open area's models and
textures again as it did when the area was first opened, apart from the
window. The window stays at hand, and meanwhile the area says "Reading
area" and its name. The area's textures fill in as they are read.

## Area Statistics

**Build › Area Statistics** shows, for the area shown last, its tiles,
its objects, and the memory that its models take. The report is a tab
of the Bottom Dock, **Resources Used**, which comes to the front. It is
a table of what is used (Tiles, Objects, Tile models, Object models,
Meshes, Triangles, Model memory, Textures), under the area's label.
Click a row, and the arrow keys move the choice. Ctrl+C copies the row.
**Close Report**, at the end of the dock's tab bar (also in the command
palette), closes the report. The report also goes when the module is
closed.
