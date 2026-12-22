---
type: Manual Page
title: Plugins
description: Install, allow, and use plugins, with their permissions and limits.
tags: [manual, plugins]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-22T08:16:14Z }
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

A plugin adds something that a team or a builder needs and that Moonglow
does not have. For example, it can add these:

- **commands**, such as a batch edit, a report, or a generator
- **checks** that run with Verify Module, such as the naming rules of a
  server

A plugin is a folder with a few text files. Anyone can
[write one](16-writing-plugins.md).

Most plugins are scripts, and a script runs in a sandbox. Since API 0.17,
a plugin can be an **external program** instead. A program has no sandbox
and runs with your rights. Thus Moonglow asks about each program
separately ([External programs](#external-programs)).

**Plugins are experimental.** The plugin API (version 0.18) may change in a
later release, as plugin writers try it.

- A plugin for an older API version runs. Each version only adds to the
  one before it.
- A plugin for a newer API version than this Moonglow has does not run.
  The Plugins tab tells you so. Update Moonglow or the plugin.

Tell us on the [issue
tracker](https://github.com/jadzziaa/moonglow-toolset/issues) what you
build with plugins, and what you miss.

## What a plugin can and cannot do

Script plugins run in a sandbox with the permissions and limits below.
[External programs](#external-programs) have the same access to your
computer as Moonglow.

A script can do these things:

- Read the open module and the game's data (2DA tables, the talk table,
  and the game's own resources).
- Propose changes to the module. It can set fields, add and remove list
  items, and write and delete resources.
- Write to the log, show its progress, and ask you a question (a message,
  yes or no, or a short form).
- Read a file or a folder that **you choose** when the plugin asks. It can
  read the files in that folder, and nothing outside it.
- Make areas and paint their terrain, as the area editor does.
- Put resources into a hak in your hak folder, **if you allow it**.
- Write files into a folder that **you chose** for it, **if you allow
  it**.
- Set cells of your project's claims table from a command, **if you allow
  it**.
- Act by itself, if the plugin says so.

**Haks.** The plugin asks the first time it writes to each hak. Close
the hak in the hak editor before a plugin, Undo, or Redo writes it.

- It adds resources to an existing hak. Moonglow keeps a copy of the old
  hak beside it (`name.hak.bak`).
- Edit › Undo takes back what the plugin did to the module, and to the
  haks that it wrote with it. Undo restores each hak. It removes a hak
  that the plugin made. It leaves a hak that changed afterward as it is.
- Redo writes the haks again.
- A command that wrote only haks has no step to undo.

**Folders.** The plugin asks the first time that it writes into each
folder.

- It replaces files with the same names. Moonglow keeps no copy of them.
- It writes only into that folder, never into a folder inside it or above
  it.

**Claims.** The command asks the first time that it sets a cell. It
changes only the rows of the areas that it sets, and it does not add rows.
Undo does not take the cells back, as it does not take back **Claim This
Area**.

**Acting by itself.** The Plugins tab lists what each plugin does by
itself. A plugin can act at these times:

- when a module is opened or saved
- before a save, to warn of what the save would write, or to stop the save
- when you place or paste objects, or when a wizard makes something
  ([below](#what-plugins-do-by-themselves))

Such a change is like a command's change, and Undo takes it back. A plugin
that needs a folder or permission to write asks once, not at every save.

- Moonglow keeps what you allowed between runs, for the plugin's code as
  it was. If someone edits the plugin's files by hand, even under the same
  version, the plugin asks again.
- The Plugins tab tells you how much you allowed. **Forget** there makes
  the plugin ask again.
- Disabling, removing, or reinstalling the plugin also makes Moonglow
  forget what you allowed.

A plugin cannot do these things:

- open files of its own choice
- write any other file
- use the network
- start other programs
- reach anything else of Moonglow's

The plugin's language has no means to do them. A plugin can use 256 MB of
its own memory, and Moonglow holds up to 512 MB for it. **Cancel** stops
it.

A plugin never changes the module itself. A command hands back a list of
edits. Moonglow applies them like your own edits, **as one step that
Edit › Undo takes back**. It applies all of them, or none if one does not
apply. A check only reads. A check that tries to edit fails.

Thus a script plugin is safe for your computer, but not for your module.
A command of an enabled plugin can change or delete anything in the module
that you run it on. Undo takes it back, and nothing is on disk until you
save. But install plugins only from people that you would trust with the
module.

## The Plugins tab

**Plugins › Manage Plugins** opens the **Plugins** tab. It is a document
tab, like the Appearance Gallery:

- It can sit beside other tabs, or split beside one.
- If **Tools › Options › General › Open editors** is As Floating Windows,
  it opens in its own window.
- **Ctrl+W** closes it.
- It works with no module open.
- Moonglow keeps it with the open tabs.

At the top, a few lines explain what a plugin is and note that plugins are
experimental. Then **Time within a save or a paste** sets how long each
plugin's handlers may take for a save, a paste, or the Finish of a wizard
(see [What plugins do by themselves](#what-plugins-do-by-themselves)).

Then come these buttons:

- **Install from File…**
- **Reload**, which reads the plugins folder again after you copy in or
  change a plugin
- **Open Folder**, which opens the plugins folder and makes it the first
  time

Then the tab shows the folder's location and lists the plugins. The whole
page scrolls.

**Remove…**, replacing a plugin, **Settings…**, the question about a
project's plugins, and a plugin's own questions each open a dialog over the
tab.

## Installing

A plugin comes as an archive (a `.zip` file) or as a folder.

**From an archive.** Choose **Plugins › Install Plugin from File**, or
**Install from File…** on the Plugins tab, and pick the archive. Moonglow
puts the plugin into its plugins folder. It brings the Plugins tab to the
front, where a line tells you the result. No part of the plugin runs, and
the plugin is off until you enable it.

- Moonglow checks the archive before it writes anything. Each plugin needs
  a manifest that Moonglow can read, written for this Moonglow's plugin
  API. Moonglow refuses an archive that is not a plugin, or whose files
  would land outside the plugin's own folder, and tells you why.
- An archive may hold several plugins, each in its own folder. These
  folders are at the top of the archive, or in the one folder at its top
  (as in a repository download). Each installs into its own folder and is
  off until you enable it.
- If a plugin is already installed, Moonglow asks before it replaces it
  (with a newer version, for example), once for each such plugin in the
  archive. An enabled plugin stays enabled, and a disabled one stays off.
- An install never replaces a folder that you copied in by hand. Remove
  that folder first.

**From a folder.** Copy the plugin's folder (the one with `plugin.cfg` in
it) into the plugins folder. Then press **Reload**.

| Linux | Windows | macOS |
| --- | --- | --- |
| `~/.local/share/moonglow/plugins` | `%APPDATA%\Moonglow\plugins` | `~/Library/Application Support/Moonglow/plugins` |

## Enabling

Every plugin is **off until you enable it**. Installing one runs none of
its code. For each plugin, the Plugins tab lists these:

- its version
- what it says it does
- who wrote it
- its license
- the commands and checks that it adds

To enable a plugin, check its box. Moonglow remembers this. For an external
program, the box first opens a question, and the program stays off until
you allow it ([External programs](#external-programs)). Some plugins have
tests. **Run Tests** beside such a plugin runs them, and the log shows each
result ([Writing plugins](16-writing-plugins.md#a-plugins-own-tests)).

If Moonglow cannot read a plugin, the tab lists what is wrong:

- its manifest has a fault
- its script is missing
- it was written for a plugin API version that this Moonglow does not have

## Removing

**Remove…** beside a plugin on the Plugins tab asks first, then deletes its
folder. Your modules keep what the plugin's commands changed.

Remove is only for plugins that you installed from an archive. For a folder
that you copied in yourself, Remove is grayed, because Moonglow deletes
only what it installed. Delete that folder yourself, and press **Reload**.

## A project's own plugins

A team can keep its plugins with its project, in one of these folders:

- a `plugins/` folder beside `nasher.cfg`
- a `plugins/` folder in a module folder
- the folder that the project's `moonglow.toml` names
  ([The project file](03-modules.md#the-project-file-moonglowtoml))

Every builder who checks out the project has these plugins, in step with
the module, with nothing to install.

**None of them runs until you allow it.** When you open the project,
Moonglow lists each plugin that you have not answered for, with what it
adds:

- its commands, and the right-click menus that they are in
- its checks
- what it does by itself
- the settings that it keeps (the team's shared settings are written into
  `moonglow.toml`)

For each plugin, choose **Allow** or **Don't Allow**.

- **Allow All** allows each plugin as it is now. It appears only when
  Moonglow asks about more than one plugin. It never allows an external
  program. Moonglow asks about those afterward.
- **Decide Later** leaves them all off and asks again at the next opening.
  If a plugin's own files change sooner (by a pull, for example), Moonglow
  asks about that plugin then. Other changes in the folder do not trigger
  this.

More rules:

- What you allow is the plugin **as it is now**. Moonglow reads its files
  when the project opens, runs what it read, and saves your answer with a
  digest of the files. When the plugin changes, it is off until you allow
  it again, and Moonglow tells you what it was. A pull with a different
  version changes it, and so does new code under the same version. The
  `tests` folder is not part of the plugin.
- While the project is open, Moonglow checks the plugins folder every few
  seconds. It reads a changed plugin again (after a pull or an edit) and
  leaves it off until you allow it as it is. It asks about a new plugin.
  You do not need to reopen the project.
- **Don't Allow** keeps the plugin off, however it changes, and Moonglow
  does not ask again. To allow it later, check it on the Plugins tab.
- Your answers are **yours alone** and are never in the project. Moonglow
  keeps them in its own folder (`project-plugins.toml` beside the plugins
  folder), by the project's place on your disk, the plugin, and the digest
  of its files.
  - A yes to a script holds for those exact files, wherever they are. After
    you move or copy the project (another clone, a worktree), Moonglow runs
    the scripts that you allowed, as they were, without asking. An external
    program is the exception, because its answer includes its place.
  - A no holds only for that project.
  - A project's files cannot answer for you. Answers that come with a
    checkout, such as a `[project_plugins]` section in a committed
    `.moonglow/user.toml`, allow nothing, and the log tells you so.
  - `mg` reads the same answers. `mg plugin allow` gives answers from a
    terminal. `mg plugin allow --prune` removes the answers for projects
    that are no longer on disk, such as a removed worktree.
- The Plugins tab lists these plugins under **This Project's Plugins**,
  with what you answered. Each box allows the plugin as it is now or turns
  it off. They have no Remove, because they are the project's files.
- A project plugin with the same id as one that you installed runs in place
  of yours while the project is open, once you allow it.
- An allowed project script runs as any script does. It is sandboxed, and
  it asks before it reads or writes a file of yours. A project's external
  program is not sandboxed, and your answers for scripts do not cover it.

A module in one file (`.mod`) has no project and no plugins of its own.

## External programs

Since API 0.17, a plugin may be its own program instead of a script, in
Python or any other language, with its own libraries. It adds commands,
checks, things done by itself, and settings, as a script does. Its manifest
names the program and its interpreter
([Writing plugins](16-writing-plugins.md#programs)).

**A program is not sandboxed.** It runs as you, with your rights. It can
read, change, and delete your files, use the network, and start other
programs. Undo takes back only the changes that it hands to Moonglow, and
nothing that the program does by itself. Only install a program from people
whom you trust with your computer as well as your module.

A program is marked **External program** beside its name on the Plugins
tab. The lists of commands and checks and the log add "(external program)"
after its name. A note over the list also says so.

**Allowing a program.** Each program stays off until you allow it
individually.

- For an installed program, check its box on the Plugins tab to open
  **Allow This Program?** Choose **Allow This Program** to turn it on.
  **Don't Allow** leaves it off until you check its box again. **Decide
  Later** leaves it off without recording an answer.
- When you open a project, Moonglow asks about its scripts first, then
  about each program separately. After **Decide Later**, it asks again the
  next time you open the project, or sooner if the program changes.

The question shows these:

- the program's name, version, and id
- what the plugin says about itself
- the commands, checks, and events that it adds
- the file that it runs
- the **interpreter** with its full path (and where the path leads, if it
  is a link)
- the plugin's **location**

If Moonglow cannot find the interpreter, it says so, and **Allow This
Program** is dimmed.

**What your yes covers.** Moonglow checks three things before it accepts an
earlier answer:

- The plugin files, including the manifest and version. Moonglow leaves out
  the `tests` folder, hidden files, and links.
- The path where Moonglow found the interpreter, and the path it leads to
  if it is a link.
- The folder of the installed plugin or the project.

If anything on this list changes, Moonglow asks again. This can happen
after a pull, an update, a change to `PATH`, or a move to another folder.
Before each job, Moonglow reads your answer again. It copies the files that
it loaded and that you approved to a private folder, runs them there, and
then removes that folder. Changes to the plugin on disk take effect when
Moonglow loads it again. A **no** holds for the place, whatever changes.

If a program checks saves and its approval changed or cannot be read, `mg`
reports the skipped check when you save. A skipped check does not block the
command-line save.

**What your yes does not cover.**

- The interpreter's own files, its libraries, and anything else that the
  program loads or reaches can change with no question.
- What the program does with your rights. Moonglow does not watch it and
  cannot take it back.
- The same files in another folder or project. Moonglow treats them as
  another program.

**What does not allow a program.**

- A yes to a project's scripts, including **Allow All**.
- An enabled plugin id, or the same files allowed elsewhere.
- A script. No script can answer for a program.
- Answers that a checkout brings in its own files. They allow nothing.
- On the command line, `--yes` and `--allow-project-plugins`. See
  [From the command line](#from-the-command-line) for what does.

Moonglow saves your answers in `external-programs.toml`, beside
`project-plugins.toml`, in its own data folder. If it cannot read an
approval, it leaves the program off and tells you in the log. If it cannot
save a **no**, the program stays off until you close Moonglow.

**In Flatpak.** A program runs in Moonglow's Flatpak sandbox. It can use
only the interpreters, libraries, and folders available there. An
interpreter that you install on the host may stay unavailable. Check the
interpreter on the Plugins tab. To use your system's interpreter, run the
AppImage instead.

**Time and stopping.** Commands and checks in the window can run until you
press **Cancel**. A handler that runs during a save or a paste has 5
seconds by default. You can change **Time within a save or a paste** on the
Plugins tab. One handler gets that time for all the resources that it checks
together.

A program must answer, send nothing more, and exit successfully within 10
seconds of its answer. If it fails, Moonglow discards any edits that it
proposed through the API. A refusal that the program already gave still
stops the save. The log shows the program's errors.

When a job stops, Moonglow tries to stop its child processes too, but a
program can leave another process running. Turning a program off prevents
future jobs. Use **Cancel** to stop a running job.

## Settings

A plugin may keep settings, such as a team's prefix, your builder code, or
how strict a check is. **Settings…** beside the plugin on the Plugins tab
opens them in a form. The form shows each setting (a tooltip tells you
more) and where Moonglow keeps it:

- **yours** is in Moonglow's own folder, for every module. `mg` also reads
  and keeps these.
- **the team's** is in the project's `moonglow.toml`, which goes to every
  builder. Save writes the setting there and leaves the rest of the file as
  it was.
- **yours, for this project** is in the project's `.moonglow/user.toml`.
  Moonglow never shares these.

**Save** keeps what changed. **Defaults** puts each setting back to the
plugin's own value. A value at its default is removed from where it was
kept. Without an open project, you cannot change the team's or project's
settings.

A plugin command may set a setting itself, such as your builder code, which
it asks for once. The log tells you what it set and where. If the command's
edits do not go in, Moonglow does not keep the value.

A project's files can hold settings that a plugin does not know, or values
of the wrong kind. Moonglow reports them in the log when the project opens,
and in the form. **Tidy Up** removes them or moves them to the file for
their scope.

A setting is a field of one of these kinds:

- text. Where the plugin says so, the text must match a pattern, and the
  field tells you while you type.
- a whole number, or a number with a fraction
- a box
- a choice
- a list, shown as a box for each choice or one line of text for each item
- a color, shown as a swatch and its `#rrggbb`
- a path. **Choose…** picks a file, or a folder where the plugin says so.

## Commands

The commands of an enabled plugin are in the **Plugins** menu and in Quick
Open (Ctrl+P, or Ctrl+Shift+P for commands only), with the plugin's name. A
plugin may suggest a key. **Tools › Options › Keyboard** lists plugin
commands with the others, and there you can give or change a key. If you
press a command's key while you type in a field, the field sets its value
first (as when you click elsewhere), and the command runs on it.

A command can be for a kind of object (placeables, creatures…), areas,
tiles, or a kind of resource (scripts). Such a command is also in these
right-click menus:

- the area view's menu, on the selected objects. For an area, it is under
  **The Area**. With nothing selected, it acts on the area.
- the area view's tile menu
- the rows and groups of the module tree
- the Outliner's rows
- the palettes' blueprints and categories
- an editor tab's menu (the Properties of a blueprint or placed object, an
  area or its Area Properties, a script, or a conversation)
- the script editor's menu
- the rows of Find References and Advanced Search

The command comes after the menu's own commands, before Delete and
Properties. It acts on what you clicked, such as every object selected in
the area view, every blueprint chosen in the palette, or every item of a
group or category. A command may be for placed objects only or blueprints
only. The Plugins tab says which menus each command is in.

From the Plugins menu, a command acts on the first of these that exists:

1. what is chosen in the pane that you last clicked (the module tree, a
   palette, or an area view)
2. the objects selected in the area view
3. the blueprints selected in the palette

A command needs an open module. It runs as other
[long work](09-build-and-test.md) does:

- A window names the command, shows its progress, and has **Cancel**.
- The Status Bar shows its name and a bar.
- A question from the command appears in that window.
- The window's heading is only the command's title. Point at it to see the
  plugin's name.
- The window behind it is not dimmed. Thus you can judge on the area a
  color that you pick.

When the command is done, the log tells you what it changed:

```text
Tag conventions: Fix Creature Tags changed 12 resources (Edit › Undo takes it back)
```

As in your own edits, Moonglow keeps the cost of an item and the hit points
and challenge rating of a creature in step after a plugin's edits in the
window.

## Exporters and importers

Since plugin API 0.6, a plugin may add ways to write the module or the
selection to a file or folder, and ways to read a file or folder into the
module.

With such a plugin enabled, **File › Export** opens a menu with Moonglow's
own **Export…** (to an ERF) and the plugins' exporters. **File › Import**
does the same for importers.

When you choose one, it first asks where:

- the file to write. The save dialog shows the exporter's kind of file.
- the file to read. The open dialog shows the kinds that the importer
  reads.
- or a folder.

The plugin's code runs after you choose, and it reaches only what you
chose.

An exporter changes nothing in the module, so there is nothing to undo, and
its files stay. The log says where they are. Some exporters work on the
selection, such as a creature sheet of the creatures chosen in the palette.
Such an exporter is grayed until you select something of its kind. What an
importer reads goes into the module as one step, and **Edit › Undo** takes
all of it back.

## Wizards

Since plugin API 0.6, a plugin's wizards are in the **Wizards** menu, under
Moonglow's own. A wizard asks its questions page by page. At its foot are
**< Back**, **Next >** (**Finish** on the last page), and **Cancel**.

- Your answers on one page may change later pages.
- A page that finds something wrong tells you and stays.
- Back keeps what you typed.
- The wizard makes nothing until Finish. What Finish makes is one step of
  Undo.
- Cancel makes nothing.

## Panels

Since plugin API 0.6, a plugin's panels are tabs of their own. **Plugins ›
Panels** shows and hides each one, with a check mark beside those that
show. Quick Open also finds panels by name.

A panel opens as editors do, as a document tab that you can split beside
the area or another editor. If **Tools › Options › General › Open editors**
is As Floating Windows, it opens in its own window. A panel belongs to no
one editor, so it is not in the Right Dock, whose panels follow the editor
in front. It stays where you put it, and Moonglow reopens it with the other
open tabs.

**Refresh** at the top of a panel draws it again. The plugin's name is
beside it. A panel shows what its plugin says, in Moonglow's own headings,
text, lists, buttons, and fields:

- An item of a list opens what it names.
- A button runs one of the plugin's commands, as its own step of Undo.
- A field (since plugin API 0.9) holds text, a number, a check, a choice,
  or a color. What you set stays until the plugin shows a different value
  there, such as the tint of another placeable that you select.
- A field may run a command when you set it, as its own step of Undo. A
  color field runs it when its picker closes. A text or number field runs
  it when you leave it. A check box or choice runs it at once.
- While its picker is open, a color field may show the color on the
  selected objects, as a form's color field does.
- A choice may show a swatch beside each option.

The panel redraws after its plugin's commands. If the plugin says so, it
also redraws after each change of the module or when the selection changes.
After a module change, it waits until you stop dragging or typing. The
plugin's code runs beside the window, so a panel never slows the window.
While the plugin draws, the panel shows what it showed before. A panel
closes when its plugin is disabled.

### Pages of Properties

Since plugin API 0.15, a plugin can show a panel as a page of the
Properties of some kinds of object, instead of its own tab. For example,
the `lock-notes` example adds a **Lock Notes** page to doors and
placeables.

- The page comes after the Variables page on the rail, and its button has
  the plugin mark.
- The panel is not in Plugins › Panels.
- The page redraws after each change of the module and shows what the
  Properties show (each object that you edit together).
- If the plugin fails, the page shows the error, and the other pages work as
  before.

See [Pages that plugins add](05-blueprints.md#pages-that-plugins-add).

## Layers

Since plugin API 0.12, a plugin's layer adds models to the 3D views of
areas. For example, the `tile-magic` example draws other tiles over an
area. The models show while the plugin is enabled. A bar over the view says
whose they are and how many there are, such as **Tile Magic shows 14
models: not saved**. To hide them in that view, clear the bar's **Show**.

You can only see the models. No part of them is in the area or your module:

- They are not saved, undone, selected, checked, or walked on.
- They are not on the minimap.
- Their lights, animation, particles, and grass are not drawn.

A layer's code runs beside the window, after edits stop. It has 250
milliseconds. If it takes longer, the view keeps the models of its last
run, and the bar tells you so. If it fails, its models go, and the log says
why.

The limits are these:

- A layer has at most 250 entries.
- All layers of an area together draw at most 500 models and 250,000
  triangles.

Moonglow leaves out the entries past a limit and always tells you. The bar
shows how many are drawn (**250 of 300 models**). The bar and the log show
how many are left out, and by which limit (**50 of 300 left out: a layer
has at most 250 entries**). A hidden layer still counts. A dense layer can
slow the view. If turning the view is slow, hide a layer to see its cost.
Then try fewer copies of the model or a simpler one.

## Shader values in previews

A script plugin can supply shader values for the area view and for
blueprint and instance previews. They apply to creatures, doors, items, and
nonstatic placeables. For example, a plugin can calculate a creature's
shape from its variables and a 2DA table. Moonglow reads the table in the
module's usual load order and does not run the module's scripts.

### Compare a preview with and without a plugin's values

1. Turn on [Shaders](04-areas.md#the-header).
2. Open **Plugins › Manage Plugins**.
3. Under the plugin's name, clear **Preview shader values**.
4. To see its values again, check **Preview shader values**.

Only the active copy of such a plugin has this box:

- If you allow a project's copy, look under **This Project's Plugins**.
- Otherwise, if you installed several copies with the same ID, Moonglow uses
  the first in folder name order.

Moonglow keeps your choice for that plugin ID across projects. The plugin
stays on, and its settings and permissions stay the same.

The tab shows how many previews use each plugin's values. **Previews off**
means that you cleared the box. **Shaders off** means that the view cannot
use the values. A fallback shader also ignores them.

- **pending** previews wait for the plugin's values.
- **deferred** previews wait for space.
- If a preview fails, read the error under the plugin's name. Choose
  **Retry** to try the failed previews again.

Moonglow applies the values after the stored shader parameters and any
placeable tint, in ascending order by plugin ID. The last value for the
same material and parameter wins. These values affect only the preview.
Moonglow never saves or exports them, and they do not change the module,
Undo, or the game.

## Checks

The checks of enabled plugins run with **Build › Verify Module**, with
Moonglow's own checks. Their findings are listed with the others:

- in **Problems**, a tab of the Bottom Dock, under its Verify Module
  heading. The Problems switch in the Status Bar opens the tab and counts
  the findings.
- in the log.

They show as warnings or errors, and each names the resource and field. A
check that fails is also an error, and the other checks still run.

A finding may have a **fix**, a button beside it in Problems and in the
log. The button says what it does ("Upper-case this tag").

- Nothing changes until you click it. Then its edits go in as one step,
  which **Undo** takes back. The button then says **Fixed**. After Undo, the
  fix is offered again.
- **Fix All**, with the count of fixes, is beside the first fix of a check.
  It makes all of that check's fixes as one step.
- A fix whose label ends in "…" asks first. It runs the plugin's command on
  the finding, and the command's form asks for what it needs.
- Moonglow works out a fix when Verify runs. If what the fix would change has
  changed since (by hand, or by another fix that did more than set fields),
  Moonglow refuses the fix, and the log tells you to verify again.

Moonglow's own checks have fixes where the right change is plain. For
example, for a tag that must be unique, the fix retags the other objects.
Another fix moves an area's variables from its ARE to its GIT.

## What plugins do by themselves

A plugin may act on what you do, as its manifest says. The Plugins tab lists
this, for example "By itself, before a save, reads each resource it writes
(are): may warn of one, or stop the save: <event id>". The id is the one
that the manifest gives the event.

**Before a save.** A plugin may read what the save would write, each
resource as it was and as it will be. It can hold them to a team's rules,
for example the tag of an area that keeps players' places.

- If the plugin has something to say, nothing is written yet. A window lists
  it, titled **Before Saving**, or **Not Saved** for a refusal.
- A **warning** is for you to weigh. **Save Anyway** writes the module as it
  is. **Cancel** writes nothing.
- A **refusal** stops the save, and the window says why. **Close** leaves the
  module unsaved.
- A warning or refusal may offer a fix (Put back TAVERN). Clicking it makes
  the change as a step that Edit › Undo takes back, then saves again, and the
  plugins read the module as it is now.
- Save As asks the same as Save.
- Before a save, a plugin never changes the module itself. You save what you
  see.
- A plugin can fail or take too long. The limit is 5 seconds, or what **Time
  within a save or a paste** sets. Then the window warns that the plugin
  could not check the save. It also warns if the program had permission and
  Moonglow can no longer confirm it. A refusal already given still stands,
  and any fix from the failed job is discarded. You can disable a broken
  plugin on the Plugins tab.
- After a save, a plugin may read what was written, for example to copy it to
  a place that you chose.

**On a paste, and on what a wizard makes.** A plugin may change what was
made, at once, in these cases:

- when you place or paste objects in an area
- when a wizard (area, creature, item, placeable, door…, the Script Wizard),
  Add to Palette, Setup Store, Copy, New Script, a new NUI window, or an
  import makes something

For example, a plugin can give a pasted waypoint its own tag, or put the
team's variable on a new area.

- Moonglow's own work comes first (your builder code in the ResRef, the
  project's store script). The plugin's work comes after.
- Both are **one step of Undo**. One Edit › Undo takes back the paste and
  what the plugin did to it.
- The log says what each plugin changed.
- Moonglow warns of a tag that a paste doubled, after the plugins run. Thus
  it does not report a tag that a plugin made unique.
- If a plugin fails here, the log says so, and what you made stays as
  Moonglow made it.

## The console

The **Console** is at the foot of the Plugins tab. Click its heading to
unfold it. There you can try the plugin API on the open module, a few lines
at a time. **Run** runs them. `mg` and `ctx` are available, as in a command.
The console shows what the code returns. Its edits go in as one step, as a
command's edits do.

```lua
return ctx.module:resources("utc")
```

```lua
for _, name in ctx.module:resources("utm") do
    ctx.edit:set(name, "MarkUp", 150)
end
```

The console needs no installed or enabled plugin. It is the quickest way to
do a one-off batch edit, and to find a resource's field names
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

`mg` has no list of enabled plugins. It runs the plugin that you name, and
the project's own plugins as you allowed them in Moonglow. `mg verify` tells
you each plugin that did not run, and why.

- `--allow-project-plugins` runs every one of the project's script plugins.
  It is for a build pipeline, where nobody is asked. It never runs an
  external program.
- `mg plugin list --project` lists the project's plugins with your answers
  and their settings.

`mg` runs an external program in two ways only, and each answers for one
program.

- `--allow-external ID=sha256:DIGEST` allows one program for one run.
  - It works with `mg plugin run`, `mg plugin test`, `mg verify`, `mg set`,
    `mg apply`, and `mg bake-walkmesh`, for a program in a folder that the
    command line names. `mg plugin list FOLDER` prints the line.
  - Moonglow checks only the id and the digest of the plugin's files. The pin
    keeps nothing, reads none of your window answers, and does not fix the
    interpreter. `mg` runs the one that `PATH` gives at that run and names it
    on standard error.
  - Give the option once for each program. If one pin is wrong, no program is
    allowed. A program that the command line names and that no pin allows is
    an error. `mg` does not skip it.
- `mg plugin allow PROJECT ID --external` answers for one program of a
  project, and `--deny` answers no. It keeps the answer in the file that the
  window uses, for the program's files, interpreter, and project location, so
  the window and `mg` share it. Without `--external`, `mg plugin allow` never
  answers for a program, even when no ids are named.

A Ctrl+C or TERM signal to `mg` while a program runs stops the program and
what it started. `mg` then fails and applies and saves nothing more.
`mg plugin check`, `mg plugin pack`, and `mg plugin install` read a program's
files and never start it.

The command line and the editor share your plugin settings in
`plugin-settings.json`. Both read the team's settings in `moonglow.toml` and
your project overrides in `.moonglow/user.toml`. Missing settings use the
plugin's defaults. `--setting ID=VALUE` overrides a value for one run. If a
plugin command changes a setting, `mg` saves it in the scope that the plugin
declared. Use `--dry-run` to see the changes without saving them. A
standalone `.mod` has no project for project settings.

`mg` applies a command's edits as given, without recalculating item costs.

`mg verify` makes a finding's fix only when `--fix` names its check.
`mg plugin test` runs the plugin's own tests
([Writing plugins](16-writing-plugins.md#a-plugins-own-tests)).

Before they save, `mg set`, `mg apply`, and `mg bake-walkmesh` ask the
plugins that `--plugins` names, and the project's plugins as you allowed
them.

- A refusal is an error, and nothing is written. For `mg bake-walkmesh`, this
  includes no hak and no rows file.
- A warning is reported, and the save goes on.

Every other command that changes a module's resources asks the project's
plugins the same way before it saves. These are `mg rename`, `mg replace`, `mg areas`,
`mg update-instances`, `mg import`, `mg compile`, `mg dialog-import`,
`mg attach`, `mg nui new`, `mg nui generate`, `mg nui import`,
`mg verify --fix`, and `mg plugin run`. Where the plugins refuse, `mg attach`
copies nothing into the user folder.

`mg` has no wizards and no paste, so a plugin's handler for those runs only by
hand (`mg plugin run --event`). Since plugin API 0.6, these also run with
`mg`:

- exporters and importers, with `mg plugin export` and `mg plugin import`
- wizards, with `mg plugin wizard`. It answers each page from `--answers` (a
  JSON file of field values by id) and `--answer`. Other fields take their
  defaults.

A panel is only in the window.

## When something goes wrong

- **A plugin's command fails.** The log has the error and the script line.
  Nothing changed. For an external program, the error has the last line that
  it wrote to standard error, and what the program did by itself stays.
- **An external program does not run.** Moonglow starts it only if it is
  allowed as it is now. The Plugins tab says "Not allowed yet" or that its
  files or interpreter changed, and the log says "its program was not
  started". Check its box to be asked again. If the interpreter is not found,
  install it, restart Moonglow, and check the box.
- **A plugin is not listed.** Its folder needs `plugin.cfg` directly in it,
  not deeper. Then press **Reload**.
- **An archive is not installed.** The log and the Plugins tab say why. For an
  archive of several plugins, they name the faulty one, and none is
  installed.
- **Moonglow misbehaves with a plugin enabled.** Start Moonglow with
  `--no-plugins`. No plugin loads, and the Plugins tab says so. A crash report
  names the enabled plugins. When you report a problem, say whether it happens
  without them.
- **"It was written for plugin API …".** The plugin needs a different
  version of Moonglow. See its author's notes.
