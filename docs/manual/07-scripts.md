---
type: Manual Page
title: Scripts
description: The script editor, finding your way in code, the compiler, and script fields.
tags: [manual, scripts, nwscript]
generated: { by: claude-code/claude-sonnet-5-6, at: 2026-12-22T05:36:59Z }
sources:
  - id: nwnsc-115
    resource: "https://github.com/nwneetools/nwnsc/releases/tag/v1.1.5"
  - id: external-compiler
    resource: "crates/mg-module/src/external_compiler.rs, ExternalCompiler and collect_messages"
  - id: script-colors
    resource: "crates/mg-ui/src/script_view.rs, element and highlight"
  - id: engine-types
    resource: "NWN:EE nwscript.nss, ENGINE_STRUCTURE_0 through ENGINE_STRUCTURE_7"
---

# Scripts

Scripts are NWScript source files (`.nss`). Moonglow compiles them into the
bytecode that the game runs (`.ncs`). To open a script in the **script
editor**, double-click it in the module tree. **Tools › New Script…** asks a
name and makes a script in the module.

**Tools › Script Editor** (Ctrl+Alt+S) opens the editor without a name or a
tree script, as in the Aurora Toolset. Use it to search the module's scripts
(**Find**, then **Find In Files**) or to read functions and constants in
Reference. It holds a new untitled script (`untitled000`, `void main()`). Its
**Save** asks the name, and then the script is the module's. Closing an
unchanged untitled script asks nothing. Closing a changed one asks to save it.
If you choose Script Editor again before you type, Moonglow shows the same
untitled script.

## The script editor

NWScript types such as `int` and `object` use the **Keyword** color, including
the eight engine types `effect`, `event`, `location`, `talent`,
`itemproperty`, `sqlquery`, `cassowary`, and `json`. `TRUE` and `FALSE` use the
**Constant** color. These names are case-sensitive. You can change the two
colors separately in **Tools › Options › Script Editor › Font and Colors**.

At 13 points, lines are 18 points apart. At other font sizes, the spacing
changes in proportion. Line numbers are at the left, right-aligned. A
bookmark's mark, or a numbered bookmark's digit, is before the number. The
editor marks the cursor's line across its whole width with a brighter number,
except while text is selected.

**View › Wrap Lines** wraps lines wider than the editor onto rows under them,
at the editor's right edge. A line wraps after a space, and a word wider than a
row wraps where the row ends. Later rows are indented as far as the line's
text, so indentation stays clear. Only the first row has a number, so numbers
stay line numbers, as the compiler, Go to Line, and the Status Bar count them.
A wrapped line does not scroll sideways. The editor marks all rows of the
cursor's line. Home and End go to the start and end of the cursor's row. Up,
Down, Page Up, and Page Down go by rows.

Wrap Lines is off at first. Aurora has no such command, and its long lines
scroll sideways. Moonglow keeps the setting after a restart, separately for the
script editor and the source of a NUI window
([NUI Creator](18-nui-creator.md)). The command has no key at first. Give it one
in Options › Keyboard (find Wrap Lines in its list), or choose it in Quick Open
(Ctrl+P).

Over the text is the script's one-row **header**, with these commands in order:

- **Save** and **Compile**, with their words.
- Then, as icons with tooltips that give the name and key, **Save As…**,
  **Print…**, **Open…**, **External Editor**, **Find…**, **Replace…**,
  **Bookmark**, **Definition**, **References**, **Rename Symbol…**, and **Used
  By**.
- At the right end, **Reference Pane** shows or hides Reference beside the
  script, as **View › Reference Pane** does. Moonglow keeps this setting after
  a restart.
- The codepage in which Moonglow reads and saves the script (below).
- **More** (…), which holds **To Scratch**.
- **OK** and **Cancel**.

OK puts the text into the module and closes the tab. Like a clean close, it
keeps the script's bookmarks, Undo history, codepage, and External Editor link
for the session. Cancel closes the script as last saved. If the script has text
not yet saved into the module, Cancel asks first, as closing the tab does (by
its ×, Ctrl+W, the tab's menu, or its window's Close). The question has three
buttons:

- **Save** puts the text into the module and closes the tab.
- **Don't Save** closes the script as last saved.
- **Cancel** keeps the script open.

You can close a script with nothing unsaved by its ×, its menu, or its header's
Cancel, or close it with that question's Save. If you open it again in the same
session, it has its bookmarks, Undo history, codepage, and External Editor
link. A script closed with Don't Save opens anew. A script deleted from the
module while closed loses what Moonglow kept.

If the editor is narrow, the header makes room in this order:

1. Save and Compile lose their words.
2. The icons go into More, from the end of the row.
3. The codepage goes into More.
4. Save and Compile go into More.

So every command stays one click away, and OK and Cancel stay at the end at all
widths. An unsaved script shows the dot on its tab. The header has no
"modified" of its own, and Save is gray while there is nothing to save. [The
header's buttons](#the-headers-buttons) describes each button. While you work in
a script, the Status Bar hints show its keys (Find, Find next, Definition,
References, Complete, Bookmark, Compile all, and Replace), as Options ›
Keyboard binds them.

Beside the text, a script brings **Reference**, with its header, to the **Right
Dock**. The Right Dock holds it while a script's tab is the editor in front,
also in the script's group. A click on an area's tab brings back the area's
panels. If the script floats in its own window, Reference is at the window's
right. In a small window, Reference narrows to half the window. Drag its edge,
in the dock or window, to narrow it to 160 points, whatever the names, which
are then cut short.

**Reference** lists the items you choose above its filter. If the panel is too
narrow for the four words, you choose from a list. The items are these.

- **Functions**, **Variables**, and **Constants** list everything that
  `nwscript.nss` declares, plus the script's own and its includes'. The
  script's own and includes' names are in the theme's text color, and the
  game's are quieter. A click on a name shows it in Help under the text and
  brings Help to the front, opening a closed Bottom Dock. Double-click a name to
  insert it at the cursor.
- **Templates** lists code templates, the game's and those in your Code
  Templates Directory (Options › Script Editor). Double-click one to insert it.

If F6 takes you to Reference, the keyboard goes into its filter. If F6 takes
you to Help, Help takes the keyboard from the text. What you type then goes
nowhere until you click back in the text.

**Help** is under the text, as wide as the text, as in the Aurora Toolset. It
is a tab of the Bottom Dock, or of the bottom pane of a script's own window. It
shows the function or constant chosen in Reference or under the cursor, as the
source has it:

- First, its documentation comment as written, with its `//` or `/* … */`,
  spaces, and list columns, so the tables of `nwscript.nss` line up as in the
  file.
- Then its declaration.

Help uses the editor's font and colors, on the editor's background. It does not
wrap lines, and a long line scrolls sideways.

The documentation is the comments directly above the declaration, with no empty
line between. `//` lines and `/* … */` blocks count the same. The comment after
the `;` on the same line also counts (`int nLast; // the last one` is about
`nLast`, not the next declaration). If there are both, the comment above comes
first. A comment with an empty line under it, such as a heading over a group of
constants, belongs to no declaration. BioWare's includes document a function
with a `/* … */` block after a `//::` line above its definition. If the
prototype has no comment, Help shows the definition's. Struct members and local
variables have the comments above and beside their lines. (The hover of
`mg lsp` has the comment's text without the markers.)

A double-click on a function's or constant's name in a script shows it in Help
and brings Help forward, as Definition does, opening a closed Bottom Dock. A
double-click on another word, such as `return` or a local variable, clears Help
and does not bring it forward.

As in the Aurora Toolset, Help changes only when you double-click a name, click
one in Reference, or use Definition. Typing a name, its `(`, and arguments does
not change it, so Help keeps showing the function you double-clicked while you
type its arguments. A completion (F2), a click in the text, and the cursor keys
also leave it.

A script brings three panels of its own to the **Bottom Dock** under the editor
area, before **Problems**, **Search Results**, and the **Log** (there whatever
is in front). They are **Compiler**, **Help**, and **Bookmarks**. Each panel has
a Status Bar switch (Log, Problems, Compiler, Help, Bookmarks, Search Results)
that opens the dock on the panel or closes it. The panels follow the script in
front, or, with two side by side, the one whose group you work in. A script in
its own window has Compiler, Help, Bookmarks, and Search Results on its
window's **bottom pane**, under the text and beside Reference. The pane takes at
most a third of the window's height, however far you drag, so the text keeps the
rest in a small window. Moonglow keeps the width of the window's Reference pane
and the height of its bottom pane that you drag to. The next script window opens
with them, even after a restart. Every kind of window keeps its own (see [The
main window](02-main-window.md#floating-windows)).

- **Compiler** shows these rows:
  - First, if checking as you type (below) found an error, a **Found as you
    type** row with the compiler's words whole, wrapped as needed. Click it to
    go to the line, or to the include's own line for an error in an include.
  - Then what the script's latest compile said. Click a message that names a
    line to go to it, also in an include.

  Each compile message starts with the time Moonglow wrote it (`14:03:27`), to
  tell two compiles apart. Right-click a row, or press Shift+F10 with the
  keyboard on it, to open its menu. Tab takes the keyboard to the rows. The
  menu has **Copy** (the message without its time) and **Copy All** (every row,
  the found-as-you-type error first). Ctrl+C copies the keyboard's row. With
  Automatically Compile Scripts on Save off, **Save** saves without compiling.
  Compiler says so and drops the last compile's message. File › Save (Ctrl+S
  when the keyboard is elsewhere) does the same for each script whose unsaved
  text it stores into the module. A compile brings Compiler to the front if the
  dock is open on a panel other than the Log. A failed compile opens the dock on
  Compiler whatever it showed.
- **Bookmarks** lists numbered bookmarks (`[1]`) and bookmarked lines with each
  line's number and text. Click one to go to it. Right-click it, or press
  Shift+F10 on it, to **Copy** or **Copy All**. Ctrl+C copies the keyboard's
  row. If the dock is open on a panel other than the Log, setting or clearing a
  bookmark brings Bookmarks to the front. A bookmark stays on its line's text.
  When you add or remove lines above it (also by Undo or Redo), it moves with
  the text. If you remove its line, it goes to the line of the change.
- **Search Results** shows what the last search found (Find In Files, Find In
  Currently Open Scripts, References), with what was searched for above the
  lines. Its switch shows the count of lines found. Click a line, or press Enter
  on the arrow keys' line, to go to it in its own script. Right-click to
  **Copy** a whole line or **Copy All**. A search that finds something opens the
  dock on Search Results, and one that finds nothing opens nothing. A script in
  its own window shows hits on the window's bottom pane. The panel holds one
  search at a time. **Edit › Find Instance** and **Edit › Find and Replace
  Text** also show results there (see [The main
  window](02-main-window.md#search-results)), and the next script search takes
  their place.

F6 also goes round to the front Bottom Dock panel, which takes the keyboard.
What you type goes nowhere until you click back in the text.

The editor works with plain line ends. Some scripts, such as BioWare's and
Moonglow's new ones, have Windows line ends (CRLF). In these:

- The cursor does not stop on a hidden character at each line's end.
- End goes to the line's last character.
- Copied text has no `\r`.

Pasted text also becomes plain line ends. On save, the script gets its own line
ends back:

- Moonglow writes an unchanged script byte for byte as it was.
- In a changed script, new lines use the file's line ends (CRLF for a CRLF
  script).
- In a file that mixes both, every unchanged line keeps its own end, wherever
  it is. Moonglow compares lines as a diff does.
- A line changed in place keeps its end.
- An added line takes the end that most lines have.

| Keys | Do |
| --- | --- |
| Ctrl+S | **Save** the script into the module, while the editor has the keyboard. It does not save the module to its file. Anywhere else, Ctrl+S saves the module. |
| Ctrl+F | Find. |
| F3 | Find the next match, from the script or from the Find Text window's field, as in Aurora. |
| Ctrl+R | Replace. |
| F2, Ctrl+Space | Complete the word at the cursor (functions, constants, variables). |
| Enter | Start a new line, indented as far as the one you start from. |
| Tab | Add one step of indentation at the cursor, as the script is indented (a tab, or the script's step of spaces, to the next multiple of the step). With no indented line to go by, Tab follows Options › Script Editor › Indent with (four spaces). On several selected lines, it indents each one step. Empty lines stay empty. |
| Shift+Tab | Outdent the selected lines, or the cursor's line, one step (a tab, or up to the indent width in spaces). |
| Page Down, Page Up | Move one page down or up. The text moves with the cursor. With Shift, select. |
| Ctrl+Z, Ctrl+Y | Undo and redo editor changes (typing, new line, indent, completion, replacement), while the editor has the keyboard. Edit › Undo and Redo and the Top Bar's Undo and Redo are then the editor's too (see below). |
| F12, Ctrl+click | Go to the definition of the name at the cursor. |
| Shift+F12 | List where the name at the cursor is used. |
| Ctrl+Shift+R | Rename the name at the cursor everywhere. |
| F5 | Set or clear a bookmark on the line. |
| Ctrl+F2, Ctrl+Shift+F2 | Go to the next bookmarked line after the cursor's, or the one before, going round from the end. Bookmarks and numbered bookmarks count alike. |
| Ctrl+Shift+1 … 9 | Set numbered bookmark 1 to 9. |
| Ctrl+1 … 9 | Go to numbered bookmark 1 to 9. |
| F7 | Compile all the scripts of the module. |

**The completion list** (F2) is as wide as its longest name, so no name breaks
over two lines, but never narrower than a short list needs. It stops at the
window's edge, where a longer name ends in "…" and its tooltip gives the whole
name and signature. The scroll bar shows only when there are more names than
fit. Up and Down choose a name, Enter or Tab puts it in, and Escape closes the
list. Beside the list, the chosen name shows its declaration and first
documentation line.
This appears at the right, or at the left near the window's edge. If neither
side has room, it appears under (or over) the list. It stays inside the window.

**Tips over names.** Point at a function or constant that the script knows (its
own, its includes', or the game's) to see its declaration and first
documentation line. Or move the cursor onto a name with the arrow keys (or
Home, End, Page Up, Page Down). The tooltip then stays under it until the next
key, click, or text scroll, and hides while the cursor is out of sight. Over a
line with an error, the error's tooltip shows instead. Neither shows while the
right-click menu is open. **Options › Script Editor › Show declarations in
tips** turns both off.

**The editor's right-click menu** has these commands:

- **Undo** and **Redo**, the script's own, gray when there is nothing to do.
- **Cut**, **Copy**, **Paste**, and **Select All**.
- **Convert Indentation to Tabs** and **to Spaces**.
- Any command that a plugin adds for scripts.

Cut and Copy are gray with no selection. A read-only game or hak script has Cut,
Copy, Paste, and Select All, with Cut and Paste gray, then **Find…** (see [The
main window](02-main-window.md)). A right-click inside the selection keeps it,
and one outside puts the cursor there. Shift+F10 opens the menu at the cursor.
Up, Down, and Enter choose.

**Undo in a script.** The editor keeps its own text history. What you type stays
in the editor until **Save** (or File › Save) puts it into the module. Only that
is a step of the module's history.

While the editor has the keyboard (its cursor shows), Ctrl+Z and Ctrl+Y,
**Edit › Undo** and **Redo**, and the Top Bar's Undo and Redo all step through
the script's history, never the module's. The menu then says plain "Undo" and
"Redo" and names no module step. A click on the menu or Top Bar takes the
keyboard from the editor but still counts as being in it. Afterward the editor
has the keyboard again, so Ctrl+Z goes on in the script. Closing a menu
opened from the editor with nothing chosen (Escape, Alt, F10, or a click on its
name) also gives the keyboard back. A click elsewhere leaves it nowhere.

You can give keys to Undo and Redo in Tools › Options › Keyboard. In the editor
they belong to the script, like Ctrl+Z and Ctrl+Y, which stay the editor's
whatever key Undo has, as in any text field. If the script has nothing to undo
or redo, the keys do nothing and are not gray.

With the keyboard elsewhere, for example after a click in the module tree, Edit
› Undo and the Top Bar's Undo are the module's and name its step, even with the
pointer over the script. The Save key also saves the module there. In a field
you typed in, Ctrl+Z is that field's. After work in a hak or 2DA editor, Undo
and Redo are that editor's (see Undo and redo in [The main
window](02-main-window.md#tabs-and-windows)).

**Replace** and **Replace All** are each one step of the script's history. While
you work in the Replace (or Find) window (the keyboard is in one of its fields,
or you just clicked its button), Edit › Undo and Redo are its script's. So
Undo right after Replace All takes the replacements back. Undo and Redo from a menu
skip steps that would only move the cursor and go to the step that changes text.

**Open…** on the header opens the **Open Script** window, which lists the
scripts that the typed name finds. It shows the module's scripts alone, its
haks' alone, or all of them with the game's. This is Aurora's Resources to Show.

- A click selects a script.
- Ctrl+click adds or removes one.
- Shift+click selects the range from the script clicked before.
- Down and Up (Page Down, Page Up) move the selection, also while you type the
  name. Shift widens it.
- Home and End go to the first and last script listed. Shift widens the
  selection to it.
- Ctrl+A selects every script listed.
- While you type in the name field, Home, End, and Ctrl+A are the field's own.
  They go to the start or end of the name, or select all of it.
- **Open** (or Enter) opens every selected script in its own tab. With none
  selected, Enter opens the first listed. Typing a name clears the selection.
- A double-click opens that script alone.
- A right-click selects the script if needed and gives **Open** (**Open N
  Selected**), **Copy Name**, and **Select All Listed**.

Only listed scripts stay selected. Choosing other resources to show deselects
the hidden scripts. Game and hak scripts open to be read.

**Find…** opens the **Find Text** window, with **Find What**, **Match Case**,
**Match Whole Word Only**, and **Search Backward**. Enter (**Find Next**) finds
the next match again and again. The keyboard stays in Find What, or in Replace
With if you pressed Enter there, so Enter never types into the script. If
nothing is found, **No results found** shows in red beside the buttons until a
search finds something. Ctrl+F opens the window from anywhere in the script's
tab or window, whether or not its text has the keyboard. Without Match Case, the
search ignores accents as well as case (`arbol` finds `Árbol` in a comment or a
string).

**Find In Currently Open Scripts** lists every match in the scripts with a tab
under Search Results, not ones closed earlier in the session. **Find In Files
(all scripts in the module)** lists every match in the module's scripts. With
either checked, the main button is **Find All**. Search Results keeps the first
10,000 lines found, and the log says how many there were.

**Replace…** opens the same window as **Replace Text**, adding **Replace With**,
**Replace**, and **Replace All**. These work in the script that opened the
window, never in one whose tab is closed.

**Used By** (on the header) opens the **References** tab on the script, listing
where the module runs or includes it:

- events of objects and areas
- conversation lines
- the module's events
- `#include` lines
- script strings that spell its name (`ExecuteScript("name", …)`)

Each entry has its line, in the scripts' codepage (below).

Moonglow reads and saves a script in the codepage of the **Options › Language**
language, Windows-1250 with Polish and Windows-1252 with English, French,
German, Italian, or Spanish. If the module's haks have an `encoding.2da`, its table is
the module's own codepage. The header names the
codepage at its right end.

NWScript has no codepage of its own. The compiler copies a string's bytes into
the compiled script, and the game shows them by its language's codepage. So a
Polish module's scripts in Windows-1250, as Aurora writes them, show their
Polish letters, and Moonglow compiles them as the game reads them. Unchanged
lines stay the same byte for byte. A character that the codepage cannot hold
(from another alphabet) is saved as `?`, and the log says which. If you choose
another language, Moonglow reads the open scripts without unsaved changes again.
A script with unsaved changes is saved in the codepage it was read in. Moonglow
gives the script to an external script editor (Options › Script Editor) in that
codepage, so set that editor to open `.nss` files with it. In VS Code, set
`"files.encoding": "windows1250"` for them.

**Indentation.** Tab indents as the open script is indented. When Moonglow opens
or rereads it, it looks at the indented lines. It takes tabs or spaces, as most
have. For spaces, the step is the one by which a line is most often further in
than the one before (two, four…). The ` * ` down the side of a `/* … */` block
does not count. A script with no indented line follows Options › Script Editor ›
Indent with.

**Edit › Convert Indentation to Tabs** and **to Spaces** (also on the right-click
menu) convert every line of the script in front:

- Each line stays as far in as it was.
- To Tabs puts a tab for each step. A leftover part of a step, for a lined-up
  column, stays as spaces.
- To Spaces puts spaces for each tab, to the next multiple of the Indent width in
  Options.

With text selected, only the lines it touches are converted. A right-click inside
the selection keeps it. From the Edit menu, the selection counts if the editor
has the keyboard when the menu opens. The conversion is one editor Undo step
(Ctrl+Z while the editor has the keyboard). Tab then indents the new way.
After a selection conversion, it follows how the script is then indented. Undoing the conversion
restores the old Tab behavior. Moonglow guesses the indentation when it reads the
script, not as you type, and does not keep the guess between sessions. Enter
still starts a new line with the spaces and tabs of the line you start from.

### The header's buttons

Open…, Find…, Replace…, and Used By are described above. **Bookmark** sets or
clears a bookmark on the cursor's line, like F5. [Finding your way in
code](#finding-your-way-in-code) covers Definition, References, and Rename
Symbol…. The other buttons are these:

- **Save** (Ctrl+S while the script's text has the keyboard, or Save's key in
  Options › Keyboard) puts the text into the module, and compiles it too with
  Automatically Compile Scripts on Save. It writes no file. **File › Save**
  writes the module (Ctrl+S with the keyboard elsewhere). A `.mod` module holds
  the script once the module is saved. For a folder or nasher project module,
  File › Save also writes the script's `.nss` file there, which the script's Save
  does not. Until then, the module has unsaved changes (the `*` in the title).
  Edit › Undo, with the keyboard outside the editor, takes back the script's
  Save. Aurora's script editor also has its own Save on Ctrl+S. A tab with text
  not yet saved into the module shows the dot and asks Save, Don't Save, or
  Cancel on close (above). Moonglow's recovery copies also keep that text.
- **Compile** saves and compiles the script. Errors go to **Compiler** and the
  log. Included scripts compile as the module has them. An include open in
  another editor with unsaved changes compiles as saved, and Compiler says so.
  Save the include first to use its changes. With **Automatically Compile Scripts
  on Save** (Options › Script Editor), Save also compiles. File › Save compiles
  the scripts whose text it saves. When a script
  is compiled or saved in these ways, Moonglow also recompiles the scripts that
  include it. If more than 24 scripts are to be compiled at once, Moonglow
  compiles them in the background. So a changed include leaves no script with an old compiled
  version.

  **Compile All Scripts** skips a script whose source and includes are as when
  Compile All last compiled them, and says how many it left alone. It remembers
  this between sessions in Moonglow's data folder, not the module. It compiles
  all scripts again in these cases:
  - the haks change
  - the content folders change
  - the compiler or its settings change
  - a compiled script is no longer the one it made

  A script compiled on its own (by Compile, a save, or with an include) also
  counts, and the next Compile All skips it. With the built-in compiler,
  `mg compile`, `mg build`, and `mg test` share this memory, so each skips what
  the others compiled. To these commands, a nasher project is one module, whether
  you name its folder or its `nasher.cfg`.
- **Save As…** saves the script under another name.
- **Print…** opens the script, with its syntax colors, in your browser to print.
- **External Editor** opens the script in the editor set in Options › Script
  Editor, and is gray until you set one. What you save there comes back into
  Moonglow. A nasher project's own file opens in place, so your editor's project
  features see it where it lives, and Moonglow rereads its saves as it does other
  outside changes. A script with changes not yet written to the project opens as
  a copy instead. Save first.
- **To Scratch** (in More) saves and compiles the script, then copies it into the
  scratch folder, for example the game's or a server's `development` folder for a
  quick fix. You choose the folder the first time, and Tools › Options › Folders
  changes it. The compiled script goes too if it compiled just now, and the debug
  file if that compile made one (Options › Script Editor › Generate Debug
  Information When Compiling Scripts).

  A script that does not compile (an include file, with no `main` or
  `StartingConditional`, or one with an error) is copied alone. Compiler says
  that it is an include file or gives the error, then says what was copied ("not
  compiled").

  Moonglow removes a compiled script or debug file of that name that the copy did
  not write, whatever its spelling (`HELLO.NCS` as well as `hello.ncs`). It may be
  left from an earlier copy, which the game would still run, or an older
  compile's debug file. Compiler and the log name what was removed. If a script
  no longer compiles, Moonglow does not copy the module's old compiled script with
  it. The module tree's Export › Copy to Scratch Folder follows the same rule
  (see [Modules](03-modules.md), also for exporting files elsewhere).

## Finding your way in code

Moonglow knows what each name in a script stands for:

- a local variable or parameter in scope
- a struct member after `.`, by the type of what is before it (a variable or
  parameter `p.nX`, another member `a.b.nX`, or a call `GetMark().vPos`)
- a function, variable, constant, or struct of the script
- one from its includes, in the compiler's reading order
- one from the engine's `nwscript.nss`

With that, Moonglow gives these commands:

- **Definition** (F12, or Ctrl+click a name) opens the declaration at its line, or a
  function's body if it has one. It scrolls to the declaration line and marks
  it. A game script or `nwscript.nss` opens read-only. Help shows the declaration
  with its comment when the script is in front again. With Floating Windows, it
  opens as a tab of your script's window (or group). With Tabs, it opens as a
  main window tab. An open script's tab comes to the front and goes to the line, so a second
  Definition reuses it. **Find** (Ctrl+F) works in it as in any read-only text
  (see [The main window](02-main-window.md), the resource browser).
- **References** (Shift+F12) lists every use of the name in the module's scripts
  in **Search Results**. Click one to go there. A local's uses are only in its
  block. A function's uses are only in scripts that include its file.
- **Rename Symbol…** (Ctrl+Shift+R) renames a function, variable, constant,
  struct, struct member, local, or parameter everywhere, as one undoable step.
  Moonglow refuses a taken name or an engine name. Compiled scripts stay valid,
  because names are not in them.

**Errors as you type**: Half a second after you stop typing, Moonglow compiles
the script (an include needs no `main`), with includes as saved, like Compile.
The first error's line gets a red wavy underline under the
text on the line. Point at it to see the error.
An error at the end of the file, on a blank line, underlines the nearest line
above with text. An error in an include underlines the `#include` line that names
it, and the tooltip says which include and line.

The Status Bar follows the script when it is the main window's front tab, or when
it is in its own window and the pointer is over it or you last clicked in it.
Then the bar shows the error in red, where the log's last line would be, whether
or not the log is open. The error is whole where there is room. Other items give
way only as far as it needs, in this order:

1. the game's folder
2. the hints, from the last
3. the words of the switches
4. the module's name is cut short
5. "Line, column" goes last

If it still does not fit, its tooltip has all of it. While the log is closed, a
warning or error logged after it shows instead. Compiler also lists the error
whole (above). Click the error to go to the underlined line. A script in its own
window also shows the error in red at the right end of the window's bottom-pane
tab bar, or only its icon if the pane is narrow. Click it the same way. Nothing
above the text comes and goes, so the text does not move. **Options › Script
Editor › Check for errors as you type** turns this off.

**Line and column.** While the Status Bar follows the script, its right end says
"Line 17, column 12". Columns count characters, and a tab is one.

Other editors get the same features through `mg lsp` (see [Command-line
tools](11-command-line.md)).

## The compiler

Moonglow has Beamdog's NWScript compiler built in, the one the game and Aurora
use, so scripts compile exactly as there.

Newer builds of that compiler refuse a function that is declared with one
return type and defined with another. Moonglow compiles it, as Aurora does.
An example is the base game's `x2_inc_cutscene`, whose `CutCreateObjectCopy`
is declared `object` and defined `void`. Every script that includes it compiles, whether it calls the function or
not, with a warning in Compiler at the line and in the log. `mg compile` gives
each warning once, with the number of scripts that had it. The warning gives:

- the function
- the declaration line and definition line
- what the game does with it

A definition that returns nothing gives the declared type's empty value
(`CutCreateObjectCopy` always returns `OBJECT_INVALID`). One that returns a value
where the declaration says `void` overwrites a variable of the calling script.
One that returns another type stops the script where the value is used. To remove
the warning, make the two agree.

Moonglow compiles one thing differently from Aurora on purpose, namely a script
that includes a file with its own `void main()`. Aurora's Build compiles the
include's `main` in place of the script:

- A condition (`int StartingConditional()`) becomes the include's `main`, which
  in the game always fails as a condition.
- A script that is only the `#include` also becomes that `main`.
- A script with no entry point, whose include has a `StartingConditional`,
  becomes that `StartingConditional`.

Moonglow compiles the script's own entry point, and compiles nothing for a
script without one (an include). It warns of each such script in Compile All's
log and in `mg compile`, giving the include's `main`, its line, and what Aurora
makes of it. A module built in Aurora and then in Moonglow counts these scripts
as changed.

You can compile with your own program, such as a newer compiler build or
`nwnsc`. Choose it in **Tools › Options › Script Editor › External Script
Compiler** (see [Options](10-options.md)). Its messages for a failed script show
in Compiler. `nwn_script_comp` 2.3.1 (neverwinter.nim) is a newer build, and as
external compiler it fails every script that includes `x2_inc_cutscene`
("FUNCTION IMPLEMENTATION AND DEFINITION DIFFER"). `#include` files come from the
module, its haks, and the game, in the game's order. Moonglow gives the program
only the scripts to compile and what they include, not the whole module, and
nothing to read from the keyboard. It stops a run after two minutes and says so.

With `nwnsc` 1.1.5, a dot in a script name can make two scripts write the same
compiled file, and the compiler takes `*` and `?` as wildcards. Moonglow leaves
names with a dot, `*`, or `?` out of the default `nwnsc` command. The dot in
`.nss` is fine. Rename such a script that has an entry point, or use the built-in
compiler.

**Build › Compile All Scripts** (F7, or **Compile** at the right end of the Top
Bar) compiles every script in the module. The log lists failures and how many
were compiled, failed, and changed (compiled bytes differ). With Generate Debug
Information, it counts debug files apart, when there are any.

**Details**, beside that line, shows each compiled script, changed ones first,
then others by name, with why Moonglow compiled it and the result. The result is
compiled again with bytes differing, compiled again with bytes the same, a new
compiled script, or the compiler's error. The reasons are these:

- Moonglow did not compile it before (nothing is remembered, as after a module's
  first Compile All, or when haks or settings changed).
- It, or something it includes, changed.
- Its compiled script was not Moonglow's (made by another tool, or changed).
- It had no compiled script.
- It had no debug file (with Generate Debug Information).
- It was asked for (compiling named scripts).

`mg compile --json` says the same per script (`compiled_scripts`: `script`,
`why`, `ok`, `changed`, `debug_changed`).

An include file is a script with no `main` and no `StartingConditional`. One in a
comment does not count. Moonglow does not compile an include file alone. It
compiles it into the scripts that include it, which it may depend on. (Aurora's
build also compiles include files and reports an error for one that does not
compile alone.) An `#include` in a comment (`//` or `/* … */`) includes nothing,
as for the compiler. So it is left out of the scripts compiled with an include
and of Verify's missing includes. Compile in an include file's own editor says
that it is an include file. **Generate Debug Information When Compiling Scripts**
(Options › Script Editor) also stores a `.ndb` with each compiled script, for
script debuggers.

## Script fields

Events, conversations, and other scripts refer to scripts by name, at most 16
characters. Every script field is a name with a drop arrow, **…**, and **Edit**.
These are the script fields:

- an area's or the module's events
- the Scripts pages of creatures, doors, encounters, placeables, triggers, and
  stores
- a trap's scripts
- a conversation line's condition and action
- a conversation's end scripts

The parts of a script field work like this:

- **The drop list** (the arrow, or Down in the field) lists the module's and
  haks' scripts, 8 at a time. Typing opens it and narrows it to names beginning
  with your text. Down and Up move, Enter or a click takes a name, and Escape
  closes it. A typed name in no list is kept as typed, such as a game script or a
  compiled hak script without source.
- **…** opens **Select Resource**, with the scripts, their count, and
  **Resources to show** (All resources, Module only, Haks only). It always opens
  on the module's scripts, with the field's name in **Resource name**, which
  narrows the list to names it begins. **Name filter** has the rows of
  `rrf_nss.2da`, from the module's copy, else a hak's, else the game's. Choosing a
  row clears the name and lists the scripts the row takes. A row is a prefix, and
  `nw`, `x0`, `x1`, and `x2` stand for one another, as Aurora reads them (Module
  lists the game's `nw_o0_`, `x0_o0_`, and `x2_o0_` scripts). **Open** puts the
  chosen script (or typed name) into the field.
- **Edit** opens the script named in the field. If the name is not a script yet,
  Edit makes it in the module, logs that, and opens it, as in Aurora. So you can
  type a new name into an event and click Edit.
- **Edit with the field empty** opens a new untitled script (`untitled000`,
  `void main()`), a `StartingConditional` condition for a conversation's "Text
  Appears When…". It is not the module's until its **Save** (or Compile, or the
  header's OK) asks its name in **Save Resource**. Then Moonglow saves it under
  that name and fills the field, as two Undo steps (script, then field). If the
  field's object was deleted or the field changed meanwhile, Moonglow leaves the
  field and the log says so. The module's Save leaves out an untitled script.
  Closing one with typed text asks Save, Don't Save, or Cancel, and Save asks the
  name first. If the name is a script open elsewhere with unsaved changes,
  **Save Resource** asks first. Its **Replace** button saves over that script
  and closes the other editor, so the script has one tab.
- **Edit on a game's or a hak's script** warns that saving makes a module copy that
  is used in its place (Aurora's words for a game script, and naming the hak for a
  hak's). **Never warn again** stops the warning, and Tools › Options › Script
  Editor › Warn before editing a game script turns it back on. The script then opens
  for editing, and Save puts it into the module.

Aurora's drop list lists every script, also the game's, and completes your typed
name without narrowing. Moonglow's lists only the module's and haks' source
scripts (`.nss`) and narrows as you type. Game scripts are in Select Resource,
under All resources.

## NUI Creator

The NUI Creator designs Enhanced Edition UI windows and writes their scripts
(**Tools › New NUI Window**). See [NUI Creator](18-nui-creator.md).
