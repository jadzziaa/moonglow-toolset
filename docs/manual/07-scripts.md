---
type: Manual Page
title: Scripts
description: Scripts - the script editor, finding your way in code, the compiler, and script fields (the drop list, Select Resource, Edit on an empty field or on a game script).
tags: [manual, scripts, nwscript]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T03:09:27Z }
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

Scripts are NWScript source files (`.nss`). Moonglow compiles them into
the bytecode that the game runs (`.ncs`). To open a script in the **script
editor**, double-click it in the module tree. **Tools › New Script…** asks
a name and makes a script in the module.

**Tools › Script Editor** (Ctrl+Alt+S) opens the editor without a name or a
script from the tree, as in the Aurora Toolset. Use it to search the
module's scripts (**Find**, then **Find In Files**) or to read the
functions and constants in Reference. The editor holds a new untitled
script (`untitled000`, `void main()`). Its **Save** asks the name, and then
the script is the module's. If you close an untitled script that you did
not change, Moonglow asks nothing. If you changed it, Moonglow asks to
save it. If you choose Script Editor again before you type, Moonglow shows
the same untitled script.

## The script editor

The editor uses the **Keyword** color for NWScript types such as `int`
and `object`, including the eight engine types `effect`, `event`, `location`,
`talent`, `itemproperty`, `sqlquery`, `cassowary`, and `json`. The editor
uses the **Constant** color for `TRUE` and `FALSE`. These names are
case-sensitive. You can change the two colors separately in **Tools ›
Options › Script Editor › Font and Colors**.

At 13 points, lines are 18 points apart. At other font sizes, the space
between lines changes in proportion. The lines have numbers at the
left, and the numbers are right-aligned. A bookmark's mark, or a numbered
bookmark's digit, is before the number. The editor marks the cursor's
line across its whole width, and the line's number is brighter. It does
not mark the line while text is selected.

**View › Wrap Lines** wraps the lines that are wider than the editor.
The rest of such a line continues on the rows under it, at the editor's
right edge. A line wraps after a space. A word that is wider than a row
wraps where the row ends. The rows after the first row start as far in as
the text of the line, so the indentation of the code stays clear. Only
the first row of a line has a number. Thus the numbers stay the numbers
of the lines, as the compiler, Go to Line, and the Status Bar count
them. A wrapped line does not scroll sideways. The editor marks all of
the rows of the cursor's line. Home and End go to the start and the end
of the row that the cursor is on. Up and Down, Page Up and Page Down go
by rows. Wrap Lines is off at first, and Aurora has no such command: its
long lines scroll sideways. Moonglow keeps the setting after a restart,
for the script editor and the source of a NUI window, each separately
([NUI Creator](18-nui-creator.md)). The command has no key at first. You
can give it a key in Options › Keyboard (find Wrap Lines in its list),
or choose it in Quick Open (Ctrl+P).

Over the text is the script's **header**, in one row. The header has
these commands, in this order:

- **Save** and **Compile**, with their words.
- Then, as icons: **Save As…**, **Print…**, **Open…**, and **External
  Editor**, **Find…** and **Replace…**, **Bookmark**, and **Definition**,
  **References**, **Rename Symbol…**, and **Used By**. The tooltip of
  each icon names it and its key.
- At the right end: **Reference Pane**, which shows or hides Reference
  beside the script. **View › Reference Pane** does the same. Moonglow
  keeps this setting after a restart.
- The codepage in which Moonglow reads and saves the script (below).
- **More** (…), which holds **To Scratch**.
- **OK** and **Cancel**.

OK puts the text into the module and closes the tab. As a clean close
does, it keeps the script's bookmarks, Undo history, codepage, and
External Editor link for the session. Cancel closes the script as it was
last saved. If the script has text that is not yet saved into the module,
Cancel asks first, as closing the tab does. You close the tab with its ×,
Ctrl+W, the tab's menu, or its window's Close. The question has three
buttons:

- **Save** puts the text into the module, as Save does, and closes the
  tab.
- **Don't Save** closes the script as it was last saved.
- **Cancel** keeps the script open.

You can close a script with nothing unsaved, by its ×, its menu, or its
header's Cancel. You can also close it with that question's Save. If you
open such a script again in the same session, it has its bookmarks, Undo
history, codepage, and External Editor link as it left them. A script
that you closed with Don't Save opens anew. A script that is deleted from
the module while it is closed loses what Moonglow kept.

If the editor is narrow, the header makes room in this order:

1. Save and Compile lose their words.
2. The icons go into More, from the end of the row.
3. The codepage goes into More.
4. Save and Compile go into More last of all.

Thus every command stays one click away. OK and Cancel stay at the end
at all widths. An unsaved script shows the dot on its tab. The header
has no "modified" of its own. Save is gray while there is nothing to
save. [The header's buttons](#the-headers-buttons), below, describes each
button. While you work in a script, the hints in the Status Bar show its
keys: Find, Find next, Definition, References, Complete, Bookmark,
Compile all, and Replace, as Options › Keyboard binds them.

Beside the text, a script brings Aurora's lists to the **Right Dock**:
**Reference**, with its header. If the script floats in a window of its
own, Reference is at the window's right instead. In a small window,
Reference narrows to half the window. If you drag Reference by its edge,
in the Right Dock or in the window, it narrows to 160 points, whatever
the names. The names are then cut short. The Right Dock is there whenever
a script's tab is the editor in front, also in the script's group. If you
click an area's tab, the area's panels come back.

**Reference** lists the items that you choose above its filter. If the
panel is too narrow for the four words, you choose from a list. The
items are:

- **Functions**, **Variables**, and **Constants**: everything that
  `nwscript.nss` declares, and the script's own and those of its
  includes. The script's own and its includes' names are in the theme's
  text color, and the game's names are quieter. A click on a name shows
  it in Help, under the text, and brings Help to the front. If the Bottom
  Dock was closed, the click opens it on Help. To insert a name at the
  cursor, double-click it.
- **Templates**: code templates, the game's and those in your Code
  Templates Directory (Options › Script Editor). To insert one,
  double-click it.

If F6 takes you to Reference, the keyboard goes into its filter. If F6
takes you to Help, Help takes the keyboard from the text. What you type
then goes nowhere, until you click back in the text.

**Help** is under the text, as wide as the text, as in the Aurora
Toolset. Help is a tab of the Bottom Dock, or of the bottom pane of a
script's own window. It shows the function or constant chosen in
Reference, or the one under the cursor, as the source has it:

- First, its documentation comment as written. Help keeps its `//` or
  `/* … */`, its spaces, and the columns of its lists. Thus the tables
  of `nwscript.nss` line up as in the file.
- Then its declaration.

Help uses the editor's font and colors, on the editor's background. Help
does not wrap its lines. A long line scrolls sideways.

The documentation is the comments directly above the declaration, with no
empty line between them. `//` lines and `/* … */` blocks count the same.
The documentation also includes the comment that follows the `;` on the
same line. For example, `int nLast; // the last one` is about `nLast`,
not about the next declaration. If there are both, the comment above
comes first. A comment with an empty line under it belongs to no
declaration. An example is a heading for a group of constants. BioWare's
includes document a function with a `/* … */` block after a `//::` line
above its definition. If the prototype has no comment of its own, Help
shows the comment of the definition. The members of a struct and local
variables have their comments too: the comments above and beside their
lines. (The hover of `mg lsp` has the comment's text without the
markers.) A double-click on a function's or a constant's name in a
script shows that name in Help and brings Help forward. Definition does
the same. If the Bottom Dock was closed, it opens. A double-click on a
word that is not a function or a constant, for example `return` or a
local variable, clears Help and does not bring it forward.

Help changes only when you double-click a name, click a name in
Reference, or use Definition, as in the Aurora Toolset. When you type a
name, its `(`, and its arguments, Help does not change. Thus Help
continues to show the function that you double-clicked while you type
the arguments of its call. A completion (F2), a click in the text, and
the cursor keys also do not change Help.

A script brings three panels of its own to the **Bottom Dock** under the
editor area: **Compiler**, **Help**, and **Bookmarks**. They come before
**Problems**, **Search Results**, and the **Log**, which are there
whatever is in front. Each panel has its switch in the Status Bar (Log,
Problems, Compiler, Help, Bookmarks, Search Results). A switch opens the
dock on its panel, or closes the dock. The panels follow the script in
front. With two scripts side by side, they follow the script whose group
you work in. A script in a window of its own has these panels on its
window's **bottom pane** instead (Compiler, Help, Bookmarks, Search
Results). The bottom pane is under the script's text, beside Reference.
That pane takes at most a third of the window's height, however far you
drag its edge. Thus the text keeps the rest in a small window. Moonglow
keeps the width to which you drag that window's Reference pane, and the
height to which you drag its bottom pane. The next script window opens
with them, also after a restart. Every kind of window keeps its own (see
[The main window](02-main-window.md#floating-windows)).

- **Compiler**: The panel shows these rows:
  - First, if checking as you type (below) found an error, a **Found as
    you type** row. The row shows the compiler's words whole, wrapped
    over as many lines as they take. Click the row to go to the line. If
    the error is in an include, the click goes to the include's own line.
  - Then, what the script's latest compile said. Click a message that
    names a line to go to that line, also in an include.

  Each message of the latest compile starts with the time when Moonglow wrote it (`14:03:27`). Thus
  you can easily tell two compiles in a row apart. To open a row's menu,
  right-click the row, or press Shift+F10 while the keyboard is on the
  row. Tab takes the keyboard to the rows. The menu has **Copy**, which
  copies the message without its time, and **Copy All**, which copies
  every row, with the error found as you type first. Ctrl+C copies the
  row that the keyboard is on. **Save** can save without a compile, when
  Automatically Compile Scripts on Save is off. Then Compiler says so,
  and it does not keep the message of the last compile. File › Save does
  the same for each script whose unsaved text it stores into the module.
  File › Save is also Ctrl+S while the keyboard is elsewhere. If the dock
  is open on a panel other than the Log, a compile brings Compiler to the
  front. A compile that failed opens the dock on Compiler, whatever the
  dock showed.
- **Bookmarks**: the numbered bookmarks (`[1]`) and the bookmarked
  lines, each with the number and text of its line. Click one to go to
  its line. To **Copy** it or to **Copy All**, right-click it, or press
  Shift+F10 while the keyboard is on it. Ctrl+C copies the row that the
  keyboard is on. If the dock is open on a panel other than the Log,
  setting or clearing a bookmark brings Bookmarks to the front.
  A bookmark stays on the text of its line. When you add or remove
  lines above it (also with Undo or Redo), the bookmark moves with its
  text. If you remove its line, the bookmark goes to the line where the
  change is.
- **Search Results**: what the last search found (Find In Files, Find In
  Currently Open Scripts, References). Over the lines, the panel shows
  what was searched for. The switch of the panel shows the count of the
  lines found. To go to a line, in its own script, click it, or press
  Enter on the line that the arrow keys are on. To **Copy** a line whole
  or to **Copy All**, right-click it. A search that finds something opens
  the dock on Search Results. A search that finds nothing opens nothing.
  A script in a window of its own shows the hits on its window's bottom
  pane. The panel holds one search at a time. **Edit › Find Instance**
  and **Edit › Find and Replace Text** also show their results there (see
  [The main window](02-main-window.md#search-results)). The next search
  of a script takes their place.

F6 also goes round to the panel in front of the Bottom Dock. That panel
then has the keyboard. What you type goes nowhere until you click back in
the text.

The editor works with plain line ends. Some scripts are saved with
Windows line ends (CRLF). BioWare's scripts and Moonglow's new scripts
are such scripts. In such a script:

- There is no hidden character at the end of each line on which the
  cursor stops.
- End goes to the last character of the line.
- Copied text has no `\r`.

Moonglow also turns text that you paste into plain line ends. When
Moonglow saves the script, the script gets its own line ends back:

- Moonglow writes a script that you did not change byte for byte as it
  was.
- In a changed script, the new lines use the file's line ends (CRLF for
  a CRLF script).
- In a file that mixes both, every line that you did not change keeps
  its own line end, wherever the line is. Moonglow compares the lines as
  a diff does.
- A line changed in place keeps the line end that it had.
- A line that you add takes the kind of line end that most of the file's
  lines have.

| Keys | Do |
| --- | --- |
| Ctrl+S | **Save** the script into the module, while the editor has the keyboard. This does not save the module to its file. Anywhere else, Ctrl+S saves the module. |
| Ctrl+F | Find. |
| F3 | Find the next match, from the script or from the field of the Find Text window, as in Aurora. |
| Ctrl+R | Replace. |
| F2, Ctrl+Space | Complete the word at the cursor (functions, constants, variables). |
| Enter | Start a new line, indented as far as the line that you start it from. |
| Tab | Add one step of indentation at the cursor, as the script is indented: a tab, or the script's step of spaces (to the next multiple of the step). If the script has no indented line to go by, Tab does as Options › Script Editor › Indent with says (four spaces). On several selected lines, Tab indents each line one step. Empty lines stay empty. |
| Shift+Tab | Outdent the selected lines, or the cursor's line, one step: a tab, or up to the indent width in spaces. |
| Page Down, Page Up | Move one page down or up. The text moves with the cursor. With Shift, select. |
| Ctrl+Z, Ctrl+Y | Undo and redo what you did in the editor (typing, a new line, an indent, a completion, a replacement), while the editor has the keyboard. Then Edit › Undo and Redo, and the Top Bar's Undo and Redo, are also the editor's (see below). |
| F12, Ctrl+click | Go to the definition of the name at the cursor. |
| Shift+F12 | List where the name at the cursor is used. |
| Ctrl+Shift+R | Rename the name at the cursor everywhere. |
| F5 | Set or clear a bookmark on the line. |
| Ctrl+F2, Ctrl+Shift+F2 | Go to the next bookmarked line after the cursor's line, or to the one before. The search goes round from the end. Bookmarks and numbered bookmarks count alike. |
| Ctrl+Shift+1 … 9 | Set numbered bookmark 1 to 9. |
| Ctrl+1 … 9 | Go to numbered bookmark 1 to 9. |
| F7 | Compile all the scripts of the module. |

**The completion list** (F2) is as wide as the longest name that it
lists. Thus no name breaks over two lines. The list is never narrower
than a short list needs. The list stops at the window's edge. There, a
longer name ends in "…", and its tooltip gives the name whole with its
signature. The list's scroll bar shows only when there are more names
than the list holds. Up and Down choose a name. Enter or Tab puts the
name in. Escape closes the list. Beside the list, the name chosen in it
shows its declaration and the first line of its documentation. This
appears at the list's right. If the window's edge is near, it appears at
the list's left. If neither side has room, it appears under the list (or
over it). It is always inside the window.

**Tips over names.** Rest the pointer on the name of a function or
constant that the script knows (its own, its includes', or the game's).
A tooltip then shows the declaration and the first line of its
documentation. You can also move the cursor onto a name with the arrow
keys (or Home, End, Page Up, Page Down). Then the same tooltip stands
under the name until the next key, click, or scroll of the text. The
tooltip hides while the cursor is out of sight. Over a line with an
error, the error's own tooltip shows instead. Neither tooltip shows while
the editor's right-click menu is open. **Options › Script Editor › Show
declarations in tips** turns both off.

**The editor's right-click menu** has these commands:

- **Undo** and **Redo**. These are the script's own. They are gray when
  there is nothing to undo or redo.
- **Cut**, **Copy**, **Paste**, and **Select All**.
- **Convert Indentation to Tabs** and **to Spaces**.
- Any command that a plugin adds for scripts.

Cut and Copy are gray when no text is selected. A script of the game or
of a hak that is open only to be read has a different menu. It has Cut, Copy, Paste, and
Select All, with Cut and Paste gray, then **Find…** (see [The main
window](02-main-window.md)). A right-click inside the selection keeps
the selection, so the menu works on it. A right-click outside the
selection puts the cursor there. Shift+F10 opens the menu at the cursor.
Up, Down, and Enter choose from the menu.

**Undo in a script.** The editor keeps its own history of the text. What
you type stays in the editor until **Save** (or File › Save) puts it into
the module. Only that is a step of the module's history.

While the editor has the keyboard (its cursor shows), these commands all
take a step of the script's history, never of the module's: Ctrl+Z and
Ctrl+Y, **Edit › Undo** and **Redo**, and the Top Bar's Undo and Redo.
The menu then says plain "Undo" and "Redo", and does not name a module
step. A click on the menu or on the Top Bar takes the keyboard from the
editor, but it still counts as being in the editor. After these
commands, the editor has the keyboard again. Thus Ctrl+Z goes on in the
script. You can open a menu from the editor and close it with nothing
chosen (Escape, Alt, F10, or a click on its name). That also gives the
keyboard back to the editor. A click elsewhere leaves the keyboard
nowhere.

You can give keys to Undo and Redo in Tools › Options › Keyboard. In the
editor, these keys belong to the script, as Ctrl+Z and Ctrl+Y do. Ctrl+Z
and Ctrl+Y stay the editor's, whatever key Undo has, as in any text
field. If there is nothing to undo or redo in the script, the keys do
nothing. They are not gray.

The keyboard can be anywhere else, for example after a click in the
module tree. Then Edit › Undo and the Top Bar's Undo are the module's,
and they name its step. This is true even with the pointer over the
script. The Save key also saves the module there. In a field that you
typed in, Ctrl+Z is that field's. After work in the editor of a hak or of
a 2DA, Undo and Redo are that editor's (see Undo and redo in [The main
window](02-main-window.md#tabs-and-windows)).

**Replace** and **Replace All** are each a step of the script's history.
While you are at work in the Replace (or Find) window, Edit › Undo and
Redo are those of its script. You are at work in that window when the
keyboard is in one of its fields, or when you just clicked its button.
Thus Undo right after Replace All takes the replacements back. From a menu, Undo and Redo pass over a step that would only move the cursor, to the step that changes the text.

**Open…** on the header of a script editor opens the **Open Script**
window. It lists the scripts that the name you type finds. It shows the
module's scripts alone, its haks' scripts alone, or all of them with the
game's scripts. This is Aurora's Resources to Show. The window works
like this:

- A click selects a script.
- Ctrl+click adds a script to the selection, or takes it away.
- Shift+click selects the scripts between it and the script clicked
  before.
- Down and Up (Page Down, Page Up) move the selection. Shift makes the
  selection wider. These keys also work while you type the name.
- Home and End go to the first and the last script listed. Shift makes
  the selection wider to it.
- Ctrl+A selects every script listed.
- While you type a name in its field, Home, End, and Ctrl+A are the
  field's own. They go to the start or end of the name, or select all of
  it.
- **Open** (or Enter) opens every selected script, each in its own tab.
  If no script is selected, Enter opens the first script listed. Typing
  in the name clears the selection.
- A double-click opens that script alone.
- A right-click on a script selects it, if it is not selected already.
  Its menu has **Open** (**Open N Selected**), **Copy Name**, and **Select
  All Listed**.

Only scripts that are listed stay selected. If you choose other resources
to show, the scripts that this hides are no longer selected. The game's
scripts and a hak's scripts open to be read.

**Find…** opens the **Find Text** window. It has **Find What**, then
**Match Case**, **Match Whole Word Only**, and **Search Backward**. Enter
(**Find Next**) finds the next match, again and again. The keyboard
stays in Find What, or in Replace With where you pressed Enter there.
Thus Enter never types into the script. If a search finds nothing, the
window says **No results found** in red beside the buttons, until a
search finds something. Ctrl+F opens the window from anywhere in the
script's tab or window, whether or not its text has the keyboard.
Without Match Case, the search ignores accents as it ignores case
(`arbol` finds `Árbol` in a comment or a string).

If you check **Find In Currently Open Scripts**, the search lists every
match in the scripts open now under Search Results. These are the
scripts with a tab. It does not search a script that was closed earlier
in the session. If you check **Find In Files (all scripts in the
module)**, the search lists every match in the module's scripts. With
either checked, the main button is **Find All**. Search Results keeps the
first 10,000 lines found. The log says how many there were.

**Replace…** opens the same window as **Replace Text**. It adds **Replace
With**, **Replace**, and **Replace All**. These work in the script from
which you opened the window. They never work in a script whose tab is
closed.

**Used By** (on the header) opens the **References** tab on the script.
It lists where the module runs or includes the script:

- the events of objects and areas;
- conversation lines;
- the module's events;
- `#include` lines;
- strings in scripts that spell its name (`ExecuteScript("name", …)`).

Each entry has its line, in the codepage of the scripts (below).

Moonglow reads and saves a script in the codepage of the language chosen
in **Options › Language**. This is Windows-1250 with Polish. It is
Windows-1252 with English, French, German, Italian, or Spanish. If the module's haks have an `encoding.2da`, the codepage is that table, the module's own `encoding.2da`. The
header names the codepage, at its right end.

NWScript has no codepage of its own. The compiler copies the bytes of a
string into the compiled script. The game shows them by the codepage of
its language. Consider a Polish module's scripts, kept in Windows-1250 as
Aurora writes them. They show their Polish letters, and Moonglow compiles
them as the game reads them. Every line that you do not change stays the
same byte for byte. If the codepage cannot hold a character (one from
another alphabet), Moonglow saves it as `?`, and the log says which
character. If you choose another language, Moonglow reads again the open
scripts that have no unsaved changes. Moonglow saves a script with
unsaved changes in the codepage that it read the script in. Moonglow
gives the script to an external script editor (Options › Script Editor)
in that codepage. Set that editor to open `.nss` files in that codepage.
In VS Code, set `"files.encoding": "windows1250"` for them.

**Indentation.** Tab indents as the open script is indented. When
Moonglow opens the script (or reads it again), it looks at its indented
lines. It takes tabs or spaces, as most of those lines have. For spaces,
it takes the step by which a line is most often further in than the line
before it (two, four…). The ` * ` down the side of a `/* … */` block does
not count. A script with no indented line goes by Options › Script
Editor › Indent with.

**Edit › Convert Indentation to Tabs** and **to Spaces** are also on the
editor's right-click menu (above). They convert every line of the script
in front:

- Each line stays as far in as it was.
- To Tabs puts a tab for each step. What is left of a step, for a column
  that is lined up, stays as spaces.
- To Spaces puts spaces for each tab, to the next multiple of the Indent
  width in Options.

If text is selected in the editor, only the lines that the selection
touches are converted. A right-click inside the selection keeps it. From
the Edit menu, the selection counts if the editor has the keyboard when
the menu opens. The conversion is one step for the editor's Undo (Ctrl+Z
while the editor has the keyboard). From then on, Tab indents in the new
way. After a conversion of a selection, Tab indents as the script is then
indented. If you take the conversion back with Undo, Tab again indents as
before. Moonglow makes the guess when it reads the script, not as you
type. Moonglow does not keep the guess from one session to the next.
Enter still starts a new line with the spaces and tabs of the line that
you start it from.

### The header's buttons

The sections above describe Open…, Find…, Replace…, and Used By.
**Bookmark** sets or clears a bookmark on the cursor's line, as F5 does.
[Finding your way in code](#finding-your-way-in-code) describes
Definition, References, and Rename Symbol…. These are the other buttons:

- **Save** (Ctrl+S while the script's text has the keyboard, or the key
  given to Save in Options › Keyboard): Save puts the text into the
  module. With Automatically Compile Scripts on Save, it also compiles
  the script. Save writes no file. **File › Save** writes the module
  (Ctrl+S while the keyboard is anywhere else). If the module is kept as
  a `.mod` file, the script is in that file once the module is saved. If
  the module is kept as a folder or a nasher project, File › Save also
  writes the script's own `.nss` file there. The script's Save does not
  write it. Until then, the module has unsaved changes (the `*` in the
  title). Edit › Undo, with the keyboard outside the editor, takes back
  the script's Save. Aurora's script editor also has its own Save on
  Ctrl+S. A script tab with text that is not yet saved into the module
  shows the dot. When you close it, it asks Save, Don't Save, or Cancel
  (above). Moonglow's recovery copies also keep that text.
- **Compile**: Compile saves and compiles this script. Errors go to
  **Compiler** and to the log. Moonglow compiles the scripts that it
  includes as the module has them. An include can be open in another
  editor with changes that are not yet saved. Moonglow then compiles it
  as it was saved, and Compiler says so. To compile with the include's
  changes, save the include first. With **Automatically Compile Scripts
  on Save** (Options › Script Editor), Save also compiles. Saving the
  module (File › Save) also compiles the scripts whose text it saves.
  When a script is compiled or saved in these ways, Moonglow compiles
  again the scripts that include it. If more than 24 scripts are to be compiled at once, Moonglow compiles them in the background. Thus a changed include file leaves none of
  them with an older compiled script.

  **Compile All Scripts** passes over a script if the script and what it
  includes are as they were when Compile All last compiled them. It says
  how many scripts it left alone. It remembers this from one session to
  the next, in Moonglow's own data folder, not in the module. It compiles
  all the scripts again in these cases:
  - the haks change;
  - the content folders change;
  - the compiler or its settings change;
  - a compiled script is no longer the one that it made.

  A script that is compiled on its own also counts as compiled. This
  applies to its Compile, to a save that compiles it, and to the scripts
  compiled with an include that they include. The next Compile All passes
  over such a script. `mg compile`, `mg build`, and `mg test` remember in
  the same place. Thus each passes over what the others compiled. This
  applies with the built-in compiler. To these commands, a nasher project
  is one module, whether you name it by its folder or by its
  `nasher.cfg`.
- **Save As…**: Save As saves the script under another name.
- **Print…**: Print opens the script, highlighted, in your browser. You
  print it from there.
- **External Editor**: This opens the script in the editor set in
  Options › Script Editor. The button is gray until you set an editor
  there. What you save in that editor comes back into Moonglow's editor.
  In a nasher project, the project's own file opens, in place. Thus your
  editor's own project features see the file where it lives. Moonglow
  reads its saves again, as it reads files that are changed outside. A
  script with changes that Moonglow did not yet write to the project
  opens as a copy instead. Save first.
- **To Scratch** (in More): This saves and compiles the script. Then it
  copies the script into the scratch folder. The first time, you choose
  that folder, for example the game's or a server's `development`
  folder, for a quick fix. Tools › Options › Folders changes it. The
  compiled script goes with the script if it compiled just now. The
  debug file goes with it if that compile made one (Options › Script
  Editor › Generate Debug Information When Compiling Scripts).

  If a script does not compile, Moonglow copies only the script. Such a script is
  an include file (no `main` or `StartingConditional`), or a script with
  an error. Compiler says that it is an include file, or gives the
  compiler's error. Then Compiler says what was copied ("not compiled").

  The folder can hold a compiled script or debug file of that name that
  the copy did not write. Moonglow removes it from the folder, whatever
  its spelling (`HELLO.NCS` as well as `hello.ncs`). Such a file can be
  one that an earlier copy left, which the game would still run. It can
  also be the debug file of an older compile. Compiler and the log name
  what Moonglow removed. If a script no longer compiles, Moonglow does
  not copy with it the compiled script that the module has from before.
  The module tree's Export › Copy to Scratch Folder follows the same rule
  (see [Modules](03-modules.md), also for exporting files to other
  places).

## Finding your way in code

Moonglow knows what each name in a script stands for:
- a local variable or parameter in scope;
- a struct's member after `.`, by the type of what is before it. That
  can be a variable or parameter (`p.nX`), another member (`a.b.nX`), or
  a function's call (`GetMark().vPos`);
- a function, variable, constant, or struct of the script itself;
- one from its includes, in the order in which the compiler reads them;
- one from `nwscript.nss`, the engine's own.

With that, Moonglow gives these commands:
- **Definition** (F12, or Ctrl+click a name): Definition opens the place
  where the name is declared, at its line. For a function, it opens the
  function's body, if it has one. A game script or `nwscript.nss` opens
  read-only instead. It scrolls to the line of the declaration, and that
  line is marked. Help shows the declaration with its comment when the
  script is in front again. With Floating Windows, the script opens as a
  tab of the window (or group) of the script that you asked from. With
  Tabs, it opens as a tab of the main window. If the script is open
  already, its tab comes to the front and goes to the line. Thus a second
  Definition into the same file uses the same tab again. **Find**
  (Ctrl+F) works in it as in any read-only text (see [The main
  window](02-main-window.md), the resource browser).
- **References** (Shift+F12): References lists every use of the name in
  the module's scripts, in **Search Results**. Click one to go there. The
  uses of a local are only in its own block. The uses of a function are
  only in the scripts that include the file that it is in.
- **Rename Symbol…** (Ctrl+Shift+R): Rename Symbol renames a function,
  variable, constant, struct, struct member, local, or parameter
  everywhere it is used, as one step that you can undo. Moonglow refuses
  a name that is already taken, and a name of the engine's. Compiled
  scripts stay valid, because names are not in them.

**Errors as you type**: Half a second after you stop typing, Moonglow
compiles the script. An include file needs no `main` for this. Moonglow
compiles it with its includes as Compile reads them: as they are saved.
The line of the first error gets a red wavy underline, under the text on
the line. Rest the pointer on the underline to see the error. An error at
the end of the file, where its line is blank, underlines the nearest line
with text above it. An error in an include underlines the `#include`
line that names that include. Its tooltip says which include and which
line.

The Status Bar follows the script in two cases. One is when the script
is the tab in front of the main window. The other is when the script is
in a window of its own, and the pointer is over that window or you last
clicked in it. While the Status Bar follows the script, the Status Bar
also says the error, in red. It says it where the log's last line would
be, whether the log is open or not. The error is whole wherever the bar
has room for it. The other items give way only as far as the error needs,
in this order:

1. the game's folder;
2. the hints, from the last;
3. the words of the switches;
4. the module's name is cut short;
5. "Line, column" goes last.

If the error does not fit even then, its tooltip has all of it. While the
log is closed, a warning or an error logged after the error shows
instead. Compiler also lists the error, whole (above). Click the error
to go to the underlined line. A script in a window of its own also says
the error at the right end of the tab bar of its window's bottom pane,
in red. If the pane is narrow, only its icon shows. Click it in the same
way. Nothing above the text comes and goes with an error, so the text
does not move. **Options › Script Editor › Check for errors as you
type** turns this off.

**Line and column.** While the Status Bar follows the script, the right
end of the Status Bar says where the cursor is: "Line 17, column 12".
Columns count characters, and a tab is one character.

Other editors get the same features through `mg lsp` (see [Command-line
tools](11-command-line.md)).

## The compiler

Moonglow has Beamdog's own NWScript compiler built in. The game and
Aurora use this compiler. Thus a script compiles in Moonglow exactly as
it compiles there.

Newer builds of that compiler refuse one thing that Moonglow compiles as
Aurora does. This is a function that is declared with one return type and
defined with another. An example is the base game's `x2_inc_cutscene`.
Its `CutCreateObjectCopy` is declared `object` and defined `void`. Every
script that includes it compiles, whether it calls the function or not.
The compile gives a warning instead. The warning is in Compiler, at the
line, and in the log. `mg compile` gives each warning once, with the
number of scripts that it was found in. The warning gives:

- the function;
- the line at which it is declared, and the line at which it is defined;
- what the game does with it.

A definition that returns nothing gives the declared type's empty value
(`CutCreateObjectCopy` always returns `OBJECT_INVALID`). A definition
that returns a value where the declaration says `void` overwrites a
variable of the script that calls it. A definition that returns another
type stops the script where the value is used. To remove the warning,
make the two agree.

Moonglow compiles one way of writing differently from Aurora, on purpose:
a script that includes a file with a `void main()` of its own. Aurora's
Build compiles the include's `main` in place of the script:

- A condition (`int StartingConditional()`) becomes the include's
  `main`. In the game, this always fails as a condition.
- A script that is only the `#include` also becomes the include's
  `main`.
- A script with no entry point of its own, whose include has a
  `StartingConditional`, becomes that `StartingConditional`.

Moonglow compiles what was written: the script's own entry point. For a
script without one, which is an include, it compiles nothing. Moonglow
warns of each such script, in the log of Compile All and through
`mg compile`. The warning gives the include's `main`, its line, and what
Aurora makes of it. If a module was built in Aurora and then in
Moonglow, Moonglow counts these scripts as changed.

You can compile with a program of your own instead, for example a newer
build of the compiler, or `nwnsc`. Choose it in **Tools › Options ›
Script Editor › External Script Compiler** (see [Options](10-options.md)).
What it says of a script that does not compile shows in Compiler.
`nwn_script_comp` 2.3.1 (neverwinter.nim) is such a build. As the
external compiler, it fails every script that includes `x2_inc_cutscene`
("FUNCTION IMPLEMENTATION AND DEFINITION DIFFER"). `#include` files come
from the module, its haks, and the game, in the game's order. Moonglow
gives the program the scripts to compile and what they include, not the
whole module. It gives the program nothing to read from the keyboard. If
a run takes more than two minutes, Moonglow stops it and says so.

With `nwnsc` 1.1.5, a dot in a script name can cause two scripts to
write the same compiled file. The compiler takes `*` and `?` as wildcards.
Moonglow leaves names with any of these characters out of the default
`nwnsc` command. The dot in `.nss` is fine. If a script with an
entry point has such a name, rename it or use the built-in compiler.

**Build › Compile All Scripts** (F7, or **Compile** at the right end of
the Top Bar) compiles every script in the module. The log lists the
failures. It says how many scripts were compiled, how many failed, and
how many changed. A changed script is a compiled script whose bytes
differ from what was there. With Generate Debug Information, the log
counts debug files apart, when there are any.

**Details**, beside that line, opens a line for each script compiled.
The changed scripts come first, then the others by name. Each line gives
the script, why Moonglow compiled it, and what came of it. The result is
one of these: compiled again with the bytes differing, compiled again
with the bytes the same, a new compiled script, or the compiler's error.
The reasons are:

- Moonglow did not compile it before. Nothing is remembered of it here,
  for example after the first Compile All of a module, or when the haks
  or settings changed.
- It, or something that it includes, changed.
- Its compiled script was not Moonglow's. Another tool made it, or it was
  changed.
- It had no compiled script.
- It had no debug file (with Generate Debug Information).
- It was asked for (compiling the scripts named).

`mg compile --json` says the same for each script (`compiled_scripts`:
`script`, `why`, `ok`, `changed`, `debug_changed`).

An include file is a script with no `main` and no `StartingConditional`.
A `main` or `StartingConditional` in a comment does not count. Moonglow
does not compile an include file on its own. It compiles the include
file into the scripts that include it, and the include file may depend
on what those scripts bring. (Aurora's build also compiles include
files, and reports an error for one that does not compile alone.) An
`#include` that is commented out (after `//`, or in a `/* … */` block)
includes nothing, as for the compiler. These leave it out: the scripts
compiled with an include that they include, and the missing includes of
Verify. Compile, in the own editor of an include file, says that it is
an include file. **Generate Debug Information When Compiling Scripts**
(Options › Script Editor) also stores a `.ndb` with each compiled script,
for script debuggers.

## Script fields

Events, conversations, and other scripts refer to scripts by name. A
name has at most 16 characters. Every script field is a name with a drop
arrow, **…**, and **Edit**. These are the script fields:

- an area's or the module's events;
- the Scripts pages of creatures, doors, encounters, placeables,
  triggers, and stores;
- a trap's scripts;
- a conversation line's condition and action;
- a conversation's end scripts.

The parts of a script field work like this:

- **The drop list** (the arrow, or Down in the field) lists the scripts
  of the module and of its haks, 8 at a time. Typing in the field opens
  the list. It narrows the list to the names that begin with what you
  typed. Down and Up move in the list. Enter takes the name that you
  moved to. A click takes a name. Escape closes the list. If you type a
  name that is in no list, Moonglow keeps it as typed. Such a name can be
  a game script's name, or the name of a script compiled in a hak without
  its source.
- **…** opens **Select Resource**. It shows the scripts, with their
  count, and **Resources to show** (All resources, Module only, Haks
  only). It always opens on the module's scripts, with the field's name
  typed in **Resource name**. That name narrows the list to the names
  that it begins. **Name filter** has the rows of `rrf_nss.2da`. Moonglow
  takes the module's own copy of that file, or else a hak's, or else the
  game's. If you choose a row, it clears the name and lists the scripts
  that the row takes. A row is a prefix, and `nw`, `x0`, `x1`, and `x2`
  stand for one another, as Aurora reads them. For example, Module lists
  the game's `nw_o0_`, `x0_o0_`, and `x2_o0_` scripts. **Open** puts the
  script chosen (or the name typed) into the field.
- **Edit** opens the script named in the field. If the name is not a
  script yet, Edit makes the script in the module, and the log says so.
  Then Edit opens it, as in Aurora. Thus you can type the name of a new
  script into an event and click Edit.
- **Edit with the field empty** opens a new script with no title
  (`untitled000`, `void main()`). For a conversation's "Text Appears
  When…", the script starts as a condition, `StartingConditional`. The
  script is not the module's until its **Save** (or Compile, or the
  header's OK) asks its name in **Save Resource**. Then Moonglow saves it
  under that name, and the field takes the name. This is two steps of
  Undo: the script, then the field. The object that the field belongs to
  can be deleted, or its field changed, meanwhile. Then Moonglow leaves
  the field as it is, and the log says so. The module's Save leaves out a
  script with no title. If you close such a script with text typed, it
  asks Save, Don't Save, or Cancel. Its Save asks the name first.
  If you give it the name of a script that is open in another editor
  with changes that are not saved, **Save Resource** asks first. Its
  button changes to **Replace**. Click Replace to save over that script.
  The other editor then closes, so the script has one tab.
- **Edit on a game's or a hak's script** first warns that, when you save
  it, the module's own copy is used in its place. For a game script, the
  warning uses Aurora's words. For a hak's script, it names the hak.
  **Never warn again** stops the warning. Tools › Options › Script
  Editor › Warn before editing a game script turns it back on. Then the
  script opens for editing, and its Save puts it into the module.

Aurora's drop list lists every script, also the game's. It completes the
name that you type, but it does not narrow the list. Moonglow's drop list
lists only the scripts of the module and of its haks, and only source
scripts (`.nss`). It narrows as you type. The game's scripts are in
Select Resource, under All resources.

## NUI Creator

The NUI Creator designs Enhanced Edition UI windows and writes their
scripts (**Tools › New NUI Window**). See [NUI
Creator](18-nui-creator.md).
