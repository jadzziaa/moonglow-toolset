---
type: Manual Page
title: Plugins
description: Plugins for the people who use them - what a plugin can and cannot do, installing, enabling and removing, a project's own plugins (asked about when the project is opened), a plugin's settings, commands, exporters and importers, wizards, panels (and pages of Properties), checks and the fixes beside their findings, what plugins do by themselves (before a save, on a paste, on what a wizard makes), the console, the command line and when something goes wrong, and how to allow one external program. Covers the permissions for scripts and external programs.
tags: [manual, plugins]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-21T12:05:52Z }
sources:
  - id: providers
    resource: crates/mg-ui/src/preview_values/mod.rs
    title: The active provider for each plugin ID
  - id: previews
    resource: crates/mg-ui/src/plugins.rs
    title: The Plugins tab and PreviewStatus
  - id: preferences
    resource: crates/mg-ui/src/settings.rs
    title: Settings::disabled_plugin_previews
  - id: materials
    resource: docs/manual/05-blueprints.md
    title: Shader Parameters and Tint
---

# Plugins

A plugin adds to Moonglow something that a team or a builder needs and
that Moonglow does not have. A plugin can add:

- **commands**: a batch edit, a report, or a generator;
- **checks** that run with Verify Module, for example the naming rules of
  a server.

A plugin is a folder with a few text files. Anyone can write one
([Writing plugins](16-writing-plugins.md)).

Most plugins are scripts, and a script runs in a sandbox. Since API 0.17,
a plugin can be an **external program** instead. A program has no
sandbox. It runs with your rights, so Moonglow asks about each one by
itself ([External programs](#external-programs)).

**Plugins are experimental.** The plugin API (version 0.18) may change in a
later release, as the people who write plugins try it.

- A plugin written for an older version of the API runs. Each version
  only adds to the version before it.
- Moonglow does not run a plugin that was written for a version that this
  Moonglow does not have. The Plugins tab tells you so. Then Moonglow, or
  the plugin, needs an update.

Tell us on the [issue
tracker](https://github.com/jadzziaa/moonglow-toolset/issues) what you
build with plugins, and what you miss.

## What a plugin can and cannot do

Moonglow runs script plugins in a sandbox. The following permissions
and limits apply to scripts. [External programs](#external-programs)
have the same access to your computer as Moonglow.

A script can do the following things.

- read the open module and the game's data (2DA tables, the talk table,
  and the game's own resources);
- propose changes to the module: fields set, list items added and
  removed, and resources written and deleted;
- write to the log, show its progress, and ask you a question (a message,
  yes or no, or a short form);
- read a file or a folder that **you choose** when the plugin asks for
  one. It can read the files in that folder, and nothing outside it.
- make areas and paint their terrain, as the area editor does;
- put resources into a hak in your hak folder, **if you allow it**:
  - The plugin asks the first time that it writes to each hak.
  - It adds resources to a hak that is there. Moonglow keeps a copy of the
    hak as it was, beside it (`name.hak.bak`).
  - Edit › Undo takes back what the plugin did to the module, and to the
    haks that it wrote with it. Undo puts each hak back as it was. If the
    plugin made the hak, Undo removes it. If a hak changed after that,
    Undo leaves it as it is.
  - Redo writes the haks again.
  - A command that wrote only haks has no step to undo.
- write files into a folder that **you chose** for it, **if you allow
  it**:
  - The plugin asks the first time that it writes into each folder.
  - It replaces files with the same names in that folder. Moonglow keeps
    no copy of them.
  - It writes only into that folder, never into a folder inside it or
    above it.
- set cells of your project's claims table, from a command, **if you
  allow it**:
  - The command asks the first time that it sets a cell.
  - It changes only the rows of the areas that it sets. It does not add
    rows.
  - Undo does not take the cells back, as it does not take back **Claim
    This Area**.
- act by itself, if the plugin says so. The Plugins tab lists what each
  plugin does by itself. A plugin can act:
  - when a module is opened or saved;
  - before a save, to warn of what the save would write, or to stop the
    save;
  - when you place or paste objects, or when a wizard makes something
    ([below](#what-plugins-do-by-themselves)).

  What the plugin changes then is a change like the change of a command.
  Undo takes it back. If the plugin asks for a folder or for permission
  to write, it asks once, not at every save:
  - Moonglow keeps what you allowed between runs, for the code of the
    plugin as it was. If someone edits the plugin's files by hand, even
    under the same version, the plugin asks again.
  - The Plugins tab tells you how much you allowed. **Forget** there makes
    the plugin ask again.
  - If you disable or remove the plugin, or install it again, Moonglow
    also forgets what you allowed.

A plugin cannot:

- open files of its own choice;
- write any other file;
- use the network;
- start other programs;
- reach anything of Moonglow's other than the above.

The reason is that the language of the plugin is given no means to do
these things. A plugin has a limit on memory: 256 MB of its own, and
512 MB of what Moonglow holds for it. **Cancel** stops it.

A plugin never changes the module itself. A command hands back a list of
edits. Moonglow applies them as it applies your own edits: **as one step
that Edit › Undo takes back**. Moonglow applies all of them, or none of
them if one does not apply. A check only reads. A check that tries to
edit fails.

Thus a script plugin is safe for your computer, but not for your module.
The command of an enabled plugin can change or delete anything in the
module that you run it on. Undo takes it back, and nothing is on disk
until you save. But install plugins only from people that you would trust
with the module.

## The Plugins tab

**Plugins › Manage Plugins** opens the **Plugins** tab. It is a document
tab, like the tab of the Appearance Gallery:

- It can be beside the other tabs, or split beside one.
- If **Tools › Options › General › Open editors** is As Floating Windows,
  it is in a window of its own.
- **Ctrl+W** closes it.
- It works with no module open.
- Moonglow keeps it with the open tabs.

At the top of the tab are a few lines on what a plugin is, and the note
that plugins are experimental. Then comes **Time within a save or a
paste**. This sets how long the handlers of each plugin may take for a
save, a paste, or the Finish of a wizard (see
[What plugins do by themselves](#what-plugins-do-by-themselves)).

Under them are these buttons:

- **Install from File…**;
- **Reload**, which reads the plugins folder again after you copy a plugin
  in or change one;
- **Open Folder**, which opens the plugins folder. The first time, it also
  makes the folder.

Then the tab shows the place of the folder on your system. The plugins are
listed below. The whole page scrolls.

Each of these asks you a question in a dialog over the tab: **Remove…**,
the replacement of a plugin, **Settings…**, the question that the plugins
of a project bring, and the questions of a plugin itself.

## Installing

A plugin comes as an archive (a `.zip` file) or as a folder.

**From an archive:** **Plugins › Install Plugin from File** takes the
archive and puts the plugin into Moonglow's plugins folder. **Install from
File…** on the Plugins tab does the same. Moonglow then brings the Plugins
tab to the front, where a line tells you the result. No part of the
plugin runs. The plugin is off until you enable it.

- Moonglow checks the archive before it writes anything. Each plugin in
  the archive must have a manifest that Moonglow can read. The manifest
  must be written for the plugin API of this Moonglow. Moonglow refuses an
  archive that is not a plugin, or whose files would land outside the
  plugin's own folder. It tells you the reason.
- An archive may hold several plugins. Each is in a folder of its own at
  the top of the archive, or in the one folder at its top, as in the
  download of a repository. Moonglow installs each plugin into a folder of
  its own. Each is off until you enable it.
- If a plugin is already installed, Moonglow asks before it replaces it,
  for example with a newer version. It asks one question for each such
  plugin in the archive. If the plugin was enabled, it stays enabled. If
  it was off, it stays off.
- An install never replaces the folder of a plugin that you copied in by
  hand. Remove that folder first.

**From a folder:** Copy the folder of the plugin (the folder with
`plugin.cfg` in it) into the plugins folder. Then press **Reload**.

| Linux | Windows | macOS |
| --- | --- | --- |
| `~/.local/share/moonglow/plugins` | `%APPDATA%\Moonglow\plugins` | `~/Library/Application Support/Moonglow/plugins` |

## Enabling

Every plugin is **off until you enable it**. When you install a plugin,
none of its code runs. The Plugins tab lists each plugin with:

- its version;
- what it says it does;
- who wrote it;
- its license;
- the commands and checks that it adds.

To enable a plugin, check its box. Moonglow remembers this. For an
external program, the box opens a question first, and the program stays
off until you allow it ([External programs](#external-programs)). Some plugins
come with tests of their own. Beside such a plugin, **Run Tests** runs
these tests, and the log tells you the result of each
([Writing plugins](16-writing-plugins.md#a-plugins-own-tests)).

If Moonglow cannot read a plugin, the tab lists it with what is wrong:

- its manifest has a fault;
- its script is missing;
- or it was written for a version of the plugin API that this Moonglow
  does not have.

## Removing

**Remove…** beside a plugin on the Plugins tab deletes the folder of the
plugin. It asks you first. Moonglow does not touch your modules: what the
commands of the plugin changed in them stays.

Remove is for plugins that you installed from an archive. For a plugin
whose folder you copied in yourself, Remove is grayed, because Moonglow
deletes only what it installed. Delete the plugin's folder yourself, and
press **Reload**.

## A project's own plugins

A team can keep its plugins with its project, in one of these folders:

- a folder `plugins/` beside `nasher.cfg`;
- a folder `plugins/` in a module folder;
- the folder that the project's `moonglow.toml` names
  ([The project file](03-modules.md#the-project-file-moonglowtoml)).

Every builder who checks out the project has these plugins, in step with
the module, and has nothing to install.

**None of them runs until you allow it.** When you open the project,
Moonglow lists each of its plugins that you have not answered for. For
each, it shows what the plugin adds:

- its commands, and the right-click menus that they are in;
- its checks;
- what it does by itself;
- the settings that it keeps. The settings that the team shares are
  written into `moonglow.toml`.

For each plugin, choose **Allow** or **Don't Allow**.

- **Allow All** allows each of the plugins as it is. It is there only when
  Moonglow asks about more than one plugin. It never allows an external
  program. Moonglow asks about each of those after this question.
- **Decide Later** leaves all of them off now, and asks again at the next
  opening. If the plugin's own files change before then (for example, by a pull), Moonglow asks about that plugin earlier. It does not do this for
  other changes in the folder.

More rules:

- What you allow is the plugin **as it is now**. Moonglow reads the
  plugin's files when the project is opened, runs the plugin from what it
  read, and keeps your answer with a digest of the files. When the plugin
  changes, it is off again, and Moonglow asks you again. Moonglow tells
  you what the plugin was. The plugin changes, for example, when a pull brings a different version, or when its code changes under the same version. The
  plugin's `tests` folder is not part of the plugin.
- While the project is open, Moonglow looks at the folder of its plugins
  every few seconds. If a plugin changed there (a pull, an edit), Moonglow
  reads it again. The plugin is off until you allow it as it is. If a
  plugin is new there, Moonglow asks about it. You do not have to open the
  project again.
- **Don't Allow** keeps the plugin off, however it changes. Moonglow does
  not ask about it again. To allow it later, check it on the Plugins tab.
- Your answers are **yours alone**, and they are never in the project.
  Moonglow keeps them in its own folder (`project-plugins.toml` beside the
  plugins folder). It keeps them by the place of the project on your disk,
  the plugin, and the digest of the plugin's files.
  - A yes to a script holds for those exact files, wherever they are. If
    you move or copy the project to a different place on disk (another
    clone, a worktree), Moonglow runs the scripts that you allowed, as
    they were, without asking again. An external program is the
    exception, because its answer includes its place.
  - A no holds only for that project.
  - The files of a project cannot answer for you. A checkout can come with
    answers of its own, for example a `[project_plugins]` section in a
    committed `.moonglow/user.toml`. Such answers allow nothing, and the
    log tells you so.
  - `mg` reads the same answers. `mg plugin allow` gives answers from a
    terminal. `mg plugin allow --prune` takes out the answers for projects
    that are no longer on disk, such as a removed worktree.
- The Plugins tab lists these plugins under **This Project's Plugins**.
  Each is marked as the project's, with what you answered. Its box allows
  it (as it is now) or turns it off. They have no Remove, because they are
  the project's files.
- If a project's plugin has the same id as a plugin that you installed,
  the project's plugin runs in place of yours while the project is open,
  once you allow it.
- An allowed project script runs as any script does. It is sandboxed, and
  it asks before it reads or writes a file of yours. A project's external
  program is not sandboxed, and what you answered for the scripts does not
  cover it.

A module that is kept in one file (`.mod`) has no project, and no plugins
of its own.

## External programs

A plugin may be a program of its own (API 0.17) in place of a script. It
can be written in Python or any other language, and it brings its own
libraries. It adds commands, checks, things done by itself, and settings,
as a script does, and the plugin's manifest names the program and its
interpreter ([Writing plugins](16-writing-plugins.md#programs)).

**A program is not sandboxed.** It runs as you, with your rights. It can
read, change, and delete your files, use the network, and start other
programs. Undo takes back only the changes that it hands to Moonglow, and
nothing that the program does by itself. Only install a program from
people whom you trust with your computer as well as your module.

You know a program by the **External program** mark beside its name on
the Plugins tab, by "(external program)" after its name in the lists of commands and
checks and in the log, and by the note over the list.

**Allowing a program.** Each program stays off until you allow it
individually.

- For an installed program, check its box on the Plugins tab to open
  **Allow This Program?** Choose **Allow This Program** to turn it on.
  **Don't Allow** leaves it off until you check its box again.
  **Decide Later** leaves it off without recording an answer.
- When you open a project, Moonglow asks about its scripts first, then
  about each program separately. If you choose **Decide Later**,
  Moonglow asks again the next time you open the project, or sooner if
  the program changes.

The question shows the program's name, version, and id, what the plugin
says of itself, the commands, checks, and events that it adds, the file
that it runs, the **interpreter** with its full path (and where the path
leads, if it is a link), and the **location** of the plugin. If Moonglow
cannot find the interpreter, it says so and **Allow This Program** is
dimmed.

**What your yes covers.** Moonglow checks three things before it
accepts an earlier answer.

- The plugin files, including the manifest and version. Moonglow
  leaves out the `tests` folder, hidden files, and links.
- The path where Moonglow found the interpreter and the path it leads
  to if it is a link.
- The folder of the installed plugin or the project.

If anything on this list changes, Moonglow asks again. This can happen
after a pull, an update, a change to `PATH`, or a move to another folder.
Before each job, Moonglow reads your answer again. It copies the files
it loaded and you approved to a private folder, runs them there, and
removes that folder afterward. Changes to the plugin on disk take
effect when Moonglow loads it again. A **no** holds for the place, whatever changes. If a program
checks saves and its approval changed or cannot be read, `mg` reports
the skipped check when you save. A skipped check does not block the
command-line save.

**What your yes does not cover.**

- The interpreter's own files, its libraries, and whatever else the
  program loads or reaches can change with no question.
- What the program does with your rights. Moonglow does not watch it, and
  cannot take it back.
- The same files in another folder or another project, which are another
  program to Moonglow.

**What does not allow a program.**

- A yes to a project's scripts, including **Allow All**.
- An enabled plugin id, or the same files allowed somewhere else.
- A script. No script can answer for a program.
- The answers that a checkout brings in its own files. They allow nothing.
- On the command line, `--yes` and `--allow-project-plugins`.
  [From the command line](#from-the-command-line) tells what does.

Moonglow saves your answers in `external-programs.toml`, beside
`project-plugins.toml`, in its own data folder. If it cannot read an
approval, Moonglow leaves the program off and tells you in the log.
If it cannot save a **no**, the program stays off until you close
Moonglow.

**In Flatpak.** A program runs in the same Flatpak sandbox as
Moonglow. It can use only interpreters, libraries and folders available
in that sandbox. Installing an interpreter on the host may leave the
program unavailable in Flatpak. Check the interpreter shown on the
Plugins tab. You can use the AppImage to run a program with your
system’s interpreter.

**Time and stopping.** Commands and checks in the window can run until
you press **Cancel**. A handler that runs during a save or a paste has
5 seconds by default. You can change **Time within a save or a paste**
on the Plugins tab. One handler gets that time for all the resources
it checks together.

A program must answer, send nothing more, and exit successfully within
10 seconds of its answer. If it fails, Moonglow discards any edits the
program proposed through the API. A refusal the program already gave
still stops the save. The log shows errors from the program.

When a job stops, Moonglow tries to stop its child processes too. A
program can leave another process running. Turning a program off prevents
future jobs. Use **Cancel** to stop a job already running.

## Settings

A plugin may keep settings: a team's prefix, your builder code, or how
strict a check is. **Settings…** beside the plugin on the
Plugins tab opens them in a form. The form shows each setting with what
it is (a tooltip tells you more) and where Moonglow keeps it:

- **yours**: in Moonglow's own folder, for every module. `mg` also reads
  and keeps these settings.
- **the team's**: in the project's `moonglow.toml`, which goes with the
  project to every builder. Save writes the setting there, and leaves the
  rest of the file as it was.
- **yours, for this project**: in the project's `.moonglow/user.toml`.
  Moonglow never shares these.

**Save** keeps what changed. **Defaults** puts each setting back to the
plugin's own value. A value that is back at its default is taken out of
the place where it was kept. Without an open project, you cannot change
the team's settings or the project's settings.

A command of a plugin may set a setting itself (your builder code, which
it asks for once). The log tells you what the command set, and
where. If the edits of the command did not go in, Moonglow does not keep
a value that the command set.

The files of a project can hold settings that a plugin does not know, or
values of the wrong kind. Moonglow tells you about them in the log when
the project is opened, and in the form. **Tidy Up** in the form takes them
out, or moves them to the file that their scope keeps them in.

A setting is a field of its kind:

- text. Where the plugin says so, the text must match a pattern, and the
  field tells you while you type.
- a whole number, or a number with a fraction;
- a box;
- a choice;
- a list: a box for each of its choices, or one line of text for each
  item;
- a color: a swatch and its `#rrggbb`;
- a path. Its **Choose…** picks a file, or, where the plugin says so, a
  folder.

## Commands

The commands of an enabled plugin are in the **Plugins** menu and in Quick
Open (Ctrl+P; Ctrl+Shift+P looks only among the commands), with the name
of the plugin. A plugin may suggest a key for a command.
**Tools › Options › Keyboard** lists plugin commands with the other
commands. There you can give any of them a key, or change its key. If you
run a command by its key while you type in a field, the command runs on
what you typed. The field sets the value first, as when you click
somewhere else.

A command can be made for a kind of object (placeables, creatures…), for
areas, for tiles, or for a kind of resource (scripts). Such a command is
also in their right-click menus:

- the menu of the area view, on the objects selected. For an area, it is
  under **The Area**. With nothing selected, it is on the area.
- the tile menu of the area view;
- the rows and groups of the module tree;
- the rows of the Outliner;
- the blueprints and categories of the palettes;
- the menu of an editor's tab: the Properties of a blueprint or of a
  placed object, an area or its Area Properties, a script, or a
  conversation;
- the menu of the script editor;
- the rows of Find References and Advanced Search.

The command comes after the menu's own commands, before Delete and
Properties. It acts on what you clicked: every object selected in the area
view, every blueprint chosen in the palette, or every item of a group or a
category. A command may be only for placed objects or only for blueprints.
The Plugins tab tells you which menus each command is in.

If you choose the command from the Plugins menu instead, it acts on what
is chosen in the pane that you last clicked in (the module tree, a
palette, or the view of an area). If there is nothing, it acts on the
objects selected in the area view. If there are none, it acts on the
blueprints selected in the palette.

A command needs an open module. It runs as other long work does ([Long
work](09-build-and-test.md)):

- A window names the command, shows its progress, and has **Cancel**.
- The Status Bar shows its name and a bar.
- If the command asks something, the question is in that window.
- The window of a plugin is headed only by the title of the command. When
  you point at the title, the name of its plugin shows.
- The window leaves the window behind it as it is, not dimmed. Thus you
  can judge on the area a color that you pick in it.

When the command is done, the log tells you what it changed:

```text
Tag conventions: Fix Creature Tags changed 12 resources (Edit › Undo takes it back)
```

In the window, Moonglow keeps some values in step when you edit. These
values also stay in step after the edits of a plugin: the cost of an
item, and the hit points and challenge rating of a creature.

## Exporters and importers

Since plugin API 0.6, a plugin may add ways to write the module, or what
is selected, to a file or a folder. It may also add ways to read a file
or a folder into the module.

If such a plugin is enabled, **File › Export** opens a menu. The menu
holds Moonglow's own **Export…** (to an ERF) and the exporters of the
plugins. **File › Import** does the same for importers.

When you choose one, it first asks where:

- the file to write. The save dialog shows the exporter's kind of file.
- the file to read. The open dialog shows the kinds that the importer
  reads.
- or a folder.

The code of the plugin runs after you have chosen. It reaches only what
you chose.

An exporter changes nothing in the module. There is nothing to undo, and
the files that it wrote stay. The log tells you where they are. Some
exporters are made for what is selected, for example a creature sheet of
the creatures chosen in the palette. Such an exporter is grayed until what
is selected is of its kind. What an importer reads goes into the module
as one step. **Edit › Undo** takes all of it back.

## Wizards

Since plugin API 0.6, the wizards of a plugin are in the **Wizards** menu,
under Moonglow's own wizards. A wizard asks its questions page by page in
its window. At its foot are **< Back**, **Next >** (on the last page,
**Finish**), and **Cancel**.

- What you give on one page may change the pages after it.
- If a page finds something wrong with what you gave, it tells you so,
  and it stays.
- Back keeps what you typed.
- The wizard makes nothing until Finish. What Finish makes is one step of
  Undo.
- Cancel makes nothing.

## Panels

The panels of a plugin are tabs of their own. **Plugins › Panels** shows
and hides each panel. A check mark is beside the panels that show. Quick
Open finds panels by name. (All of this applies since plugin API 0.6.)

A panel opens as editors do: as a document tab beside the other tabs,
which you can split beside the area or another editor. If **Tools ›
Options › General › Open editors** is As Floating Windows, it opens in a
window of its own. A panel belongs to no one editor. Thus it is not in the
Right Dock, whose panels follow the editor in front. It stays where you
put it. Moonglow opens it again with the other open tabs.

**Refresh** at the top of a panel draws the panel again. The name of the
plugin is beside it. A panel shows what its plugin says, in Moonglow's own
headings, text, lists, buttons, and fields:

- An item of a list opens what it names.
- A button runs one of the plugin's commands, with its own step of Undo.
- A field (since plugin API 0.9) is a field of a form: text, a number, a
  check, a choice, or a color. It stays: what you set in it stays until
  the plugin shows a different value there, for example the tint of a
  different placeable that you select.
- A field may run one of the plugin's commands when you set it, with its
  own step of Undo. A color field runs it when its picker closes. A text
  field or a number field runs it when you leave it. A check box or a
  choice runs it at once.
- While its picker is open, a color field may show the color on the
  selected objects, as the color field of a form does.
- A choice may show a swatch beside each of its options.

The panel is drawn again by itself after the commands of its plugin. If
its plugin says so, the panel is also drawn again after each change of the
module, or when the selection changes. After a change of the module, this
happens once you stop, not while you drag or type. The code of the plugin
runs beside the window. Thus a panel never slows the window down: while
the plugin draws, the panel shows what it showed before. A panel goes
when its plugin is disabled.

### Pages of Properties

Since plugin API 0.15, a plugin can show a panel as a page of the
Properties of some kinds of object, in place of a tab of its own. For
example, the `lock-notes` example adds a **Lock Notes** page to doors and
placeables. The page comes after the Variables page on the rail, and its
button has the plugin mark. Such a panel is not in Plugins › Panels. The
page is drawn again after each change of the module, and it shows what
the Properties show (each of the objects that you edit together). If the
plugin fails, the page shows the error, and the other pages work as
before. See [Pages that plugins add](05-blueprints.md#pages-that-plugins-add).

## Layers

Since plugin API 0.12, a layer of a plugin adds models to the 3D views of
the areas. The `tile-magic` example draws other tiles over an area. The
models are there while the plugin is enabled. A bar over the view tells
you whose they are and how many there are: **Tile Magic shows 14 models:
not saved**. To hide them in that view, clear the bar's **Show**.

You can only see the models. No part of them is in the area or in your
module:

- they are not saved, undone, selected, checked, or walked on;
- they are not on the minimap;
- their lights, animation, particles, and grass are not drawn.

The code of a layer runs beside the window, once edits have stopped. It
has 250 milliseconds. If it takes longer, the view keeps the models of
its last run, and the bar tells you so. If it fails, its models go, and
the log tells you why.

These are the limits:

- A layer has at most 250 entries.
- All the layers of an area together draw at most 500 models and 250,000
  triangles.

Moonglow leaves out the entries past a limit, but it always tells you.
The bar tells you how many are drawn (**250 of 300 models**). The bar and
the log tell you how many are left out, and by which limit (**50 of 300
left out: a layer has at most 250 entries**). A hidden layer still counts.
A dense layer can still slow the view. If turning the view is slow,
hide a layer to see how much time it costs. Try showing fewer
copies of the model or using a simpler one.

## Shader values in previews

A script plugin can supply shader values for the area view and for
blueprint and instance previews. These values apply to creatures,
doors, items, and nonstatic placeables. For example, a plugin can calculate a
creature's shape from its variables and a 2DA table. Moonglow reads the
table in the module's usual load order. It does not run the module's
scripts.

### Compare a preview with and without a plugin's values

1. Turn on [Shaders](04-areas.md#the-header).
2. Open **Plugins › Manage Plugins**.
3. Under the plugin's name, clear **Preview shader values**.
4. To see its values again, check **Preview shader values**.

Only the active copy of a plugin that supplies these values has this box.
If you allow a project's copy, look under **This Project's Plugins**.
Otherwise, if you installed multiple copies with the same ID, Moonglow
uses the first one in folder name order. Moonglow keeps your choice for
that plugin ID across projects. The plugin stays on. Its settings and
permissions stay the same.

The tab shows how many previews use each plugin's values. **Previews
off** means you cleared the box. **Shaders off** means the view cannot
use the values. A fallback shader also ignores them.

- **Pending** previews wait for the plugin's values.
- **Deferred** previews wait for space to become available.
- If a preview fails, read the error under the plugin's name. Choose
  **Retry** to try its failed previews again.

Moonglow applies the values after the stored shader parameters and any
placeable tint. It applies them in ascending order by plugin ID. The last
value for the same material and parameter wins. These values affect
only the preview. Moonglow never saves or exports them. They make no
change to the module, Undo, or the game.

## Checks

The checks of an enabled plugin run with **Build › Verify Module**, with
Moonglow's own checks. Their findings are listed with the other findings:

- in **Problems**, a tab of the Bottom Dock, under its Verify Module
  heading. The Problems switch in the Status Bar opens the tab and counts
  the findings.
- in the log.

They show as warnings or errors. Each names the resource and the field. A
check that fails is also reported as an error, and the other checks still
run.

A finding may come with a **fix**. A fix is a button beside the finding,
in Problems and in the log. The button tells you what it does ("Upper-case
this tag").

- Nothing changes until you click it. Then its edits go in as one step,
  which **Undo** takes back. The button then says **Fixed**. Undo offers
  the fix again.
- **Fix All**, with the count of the fixes, is beside the first fix of a
  check. It makes every fix of that check, as one step.
- A fix whose label ends in "…" asks first. It runs the plugin's command
  on the finding, and the form of the command asks for what it needs.
- Moonglow works out a fix when Verify runs. If what the fix would change
  has changed since, Moonglow refuses the fix, and the log tells you to
  verify again. Such a change is a change by hand, or by another fix that
  did more than set fields.

Moonglow's own checks have fixes where the right change is plain. For
example: a tag that must be unique gets the other objects retagged. The
variables of an area in its ARE are moved to its GIT.

## What plugins do by themselves

A plugin may act on what you do, as its manifest says. The Plugins tab
lists this: "By itself, before a save, reads each resource
it writes (are): may warn of one, or stop the save: <event id>". The id
is the one that the manifest gives the event.

**Before a save.** A plugin may read what the save would write: each
resource as it was, and as it will be. It may hold the resources to the
rules of a team, for example the tag of an area that the places of
players are kept by.

- If the plugin has something to say, nothing is written yet. A window
  lists what it says: **Before Saving**, or **Not Saved** for a refusal.
- A **warning** is for you to weigh. **Save Anyway** writes the module as
  it is. **Cancel** writes nothing.
- A **refusal** stops the save. The window tells you why. **Close** leaves
  the module unsaved.
- Beside a warning or a refusal, a plugin may offer a fix (Put back
  TAVERN). If you click it, it makes the change as a step that Edit › Undo
  takes back. Then it saves again, and the plugins read the module as it
  is now.
- Save As is asked about as Save is.
- Before a save, a plugin never changes the module itself: you save what
  you see.
- A plugin can fail, or take longer than it may. The limit is 5 seconds,
  or what **Time within a save or a paste** on the Plugins tab sets. Then
  the window warns that the plugin could not check the save. It also
  warns if the program had permission and Moonglow can no longer confirm
  it. If a handler already refused the save, the refusal still stands
  and any fix from the failed job is discarded. You can disable a
  broken plugin on the Plugins tab.
- After a save, a plugin may read what was written, for example to copy
  it to a place that you chose.

**On a paste, and on what a wizard makes.** A plugin may at once change
what was made in these cases:

- when you place or paste objects in an area;
- when one of these makes something: a wizard (area, creature, item,
  placeable, door…, the Script Wizard), Add to Palette, Setup Store, Copy,
  New Script, a new NUI window, or an import.

A plugin can give a pasted waypoint a tag of its own, or put
the team's variable on a new area.

- Moonglow's own work comes first (your builder code in the ResRef, the
  project's store script). The plugin's work comes after.
- Both are **one step of Undo**: one Edit › Undo takes back the paste and
  what the plugin did to it.
- The log tells you what each plugin changed.
- Moonglow warns of a tag that a paste doubled. This warning comes after
  the plugins. Thus Moonglow does not report a tag that a plugin made the
  copy's own.
- If a plugin fails there, the log tells you so, and what you made is as
  Moonglow made it.

## The console

The Plugins tab has a **Console** at its foot. To unfold it, click its
heading. In the console, you can try the plugin API on the open module,
one line or a few lines at a time. **Run** runs them. `mg` and `ctx` are
available, as in a command. The console shows what the code returns. The
edits of the code go in as one step, as the edits of a command do.

```lua
return ctx.module:resources("utc")
```

```lua
for _, name in ctx.module:resources("utm") do
    ctx.edit:set(name, "MarkUp", 150)
end
```

The console needs no installed or enabled plugin. It is the quickest way
to do a one-off batch edit. It is also the quickest way to find out the
names of the fields of a resource
(`return ctx.module:gff("guard.utc")`).

## From the command line

`mg` runs plugins without the window, for build pipelines
([Command-line tools](11-command-line.md)):

```text
mg plugin list ~/.local/share/moonglow/plugins
mg plugin run mymodule.mod plugins/tag-conventions fix-tags --dry-run
mg plugin run mymodule.mod plugins/house-rules area-tags --event --was last-release.mod
mg set mymodule.mod tavern.are Tag=INN --plugins plugins/house-rules
mg plugin run mymodule.mod plugins/set-local set-local --select "tavern.git/Placeable List[3]" --answer name=role --answer value=workbench
mg verify mymodule.mod --plugins plugins/tag-conventions
mg verify mymodule.mod --plugins plugins/tag-conventions --fix example.tag-conventions/tag-case
mg verify myproject --allow-project-plugins
mg plugin list --project myproject
mg plugin allow myproject example.builder-tags
mg plugin allow myproject example.program-tags --external
mg plugin run myproject myproject/plugins/builder-tags prefix-tags --select guard.utc --setting code=ab
mg plugin test plugins/tag-conventions
mg plugin test plugins/program-tags --allow-external example.program-tags=sha256:DIGEST
mg plugin export mymodule.mod plugins/creature-sheet creatures-csv creatures.csv
mg plugin import mymodule.mod plugins/creature-sheet creatures-csv creatures.csv
mg plugin wizard mymodule.mod plugins/store-wizard new-store --answers store.json --answer kind=Smith
mg plugin install tag-conventions-1.0.0.zip plugins
mg plugin remove example.tag-conventions plugins
```

`mg` has no list of enabled plugins. It runs the plugin that you name. It
also runs the project's own plugins as you allowed them in Moonglow.
`mg verify` tells you each plugin that did not run, and why.
`--allow-project-plugins` runs every one of the project's script plugins.
It is for a build pipeline, where nobody is asked. It never runs an
external program.
`mg plugin list --project` lists the project's plugins with what you
answered and with their settings.

`mg` runs an external program in two ways only, and each answers for one
program.

- `--allow-external ID=sha256:DIGEST` allows one program for one run. It
  goes with `mg plugin run`, `mg plugin test`, `mg verify`, `mg set`,
  `mg apply`, and `mg bake-walkmesh`, and it is for a program in a folder
  that the command line names. `mg plugin list FOLDER` prints the line.
  Moonglow checks the id and the digest of the plugin's files, and nothing
  else. The pin keeps nothing, reads none of your answers in the window,
  and does not fix the interpreter. `mg` runs the one that the `PATH` gives
  at that run and says which on standard error. Give the option once for
  each program. If one pin is wrong, no program is allowed. A program that
  the command line names and that no pin allows is an error. `mg` does not
  skip it.
- `mg plugin allow PROJECT ID --external` answers for one program of a
  project, and `--deny` answers no. It keeps the answer in the file that the
  window uses, for the program's files, its interpreter, and the project's
  place, so the window and `mg` share it. Without `--external`, `mg
  plugin allow` never answers for a program, even when no ids are named.

A Ctrl+C or a TERM signal that `mg` gets while a program runs stops the
program and what it started. `mg` then ends with a failure and applies and
saves nothing more. `mg plugin check`, `mg plugin pack`, and
`mg plugin install` read a program's files and never start it.

The command line and the editor share your plugin settings in
`plugin-settings.json`. Both read the team's settings in `moonglow.toml`
and your project overrides in `.moonglow/user.toml`. Missing settings
use the plugin's defaults. `--setting ID=VALUE` overrides a value for
one run. If a plugin command changes a setting, `mg` saves it in the
scope the plugin declared. Use `--dry-run` to see the changes without
saving them. A standalone `.mod` has no project in which to save project
settings.

`mg` applies a command's edits as given, without recalculating item costs.

`mg verify` makes the fix of a finding only when `--fix` names its check.
`mg plugin test` runs the plugin's own tests
([Writing plugins](16-writing-plugins.md#a-plugins-own-tests)).

`mg set`, `mg apply`, and `mg bake-walkmesh` ask the plugins that
`--plugins` names before they save. They also ask the project's plugins,
as you allowed them.

- A refusal is an error, and nothing is written. For `mg bake-walkmesh`,
  this includes no hak and no rows file.
- A warning is told, and the save goes on.

Every other command that changes the resources of a module asks the
project's plugins in the same way before it saves. These commands are:
`mg rename`, `mg replace`, `mg areas`, `mg update-instances`,
`mg import`, `mg compile`, `mg dialog-import`, `mg attach`, `mg nui new`,
`mg nui generate`, `mg nui import`, `mg verify --fix`, and
`mg plugin run`. Where the plugins refuse, `mg attach` copies nothing into
the user folder.

`mg` has no wizards and no paste. Thus a plugin's handler of those runs
only by hand (`mg plugin run --event`). Since plugin API 0.6, these also
run with `mg`:

- the exporters and importers of a plugin, with `mg plugin export` and
  `mg plugin import`;
- its wizards, with `mg plugin wizard`. The command answers each page from
  `--answers` (a JSON file of the values of the fields, by id) and from
  `--answer`. The other fields take their defaults.

A panel is only in the window.

## When something goes wrong

- **A plugin's command fails.** The log has the error, with the line of
  the script. Nothing was changed. For an external program, the error has
  the last line that the program wrote to its standard error, and what the
  program did by itself stays.
- **An external program does not run.** Moonglow starts it only if it is
  allowed as it is now. The Plugins tab says "Not allowed yet" or that its
  files or its interpreter changed, and the log says "its program was not
  started". Check its box to be asked again. If the interpreter is not
  found, install it, start Moonglow again, and check the box.
- **A plugin is not listed.** The folder of the plugin needs `plugin.cfg`
  directly in it, not in a folder deeper. Then press **Reload**.
- **An archive is not installed.** The log and the Plugins tab tell you
  why. For an archive of several plugins, they tell you which plugin is at
  fault. Then none of the plugins is installed.
- **Moonglow misbehaves with a plugin enabled.** Start Moonglow with
  `--no-plugins`. No plugin is then loaded, and the Plugins tab tells you
  so. A crash report names the enabled plugins. When you report a
  problem, say whether it happens without them.
- **"It was written for plugin API …".** The plugin needs a different
  version of Moonglow. See the notes of its author.
