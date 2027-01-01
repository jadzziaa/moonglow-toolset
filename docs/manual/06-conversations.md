---
type: Manual Page
title: Conversations
description: The Conversation Editor, Quick Scripts, the Script Wizard, backups, and writing conversations elsewhere.
tags: [manual, conversations]
generated: { by: codex/gpt-6.3-astra, at: 2027-01-01T22:09:25Z }
sources:
  - id: quick-scripts
    resource: crates/mg-ui/src/dialog_view/quick.rs, crates/mg-ui/tests/app/conversations.rs
    title: First visits, player races, and end scripts
verified:
  - { by: codex/gpt-6.3-astra, at: 2027-01-01T22:09:25Z }
---

# Conversations

Choose **Tools › New Conversation** to create a conversation (`.dlg`).
To open it in the **Conversation Editor**, double-click it in the module tree.

- Above the tree, the header has commands to edit lines and change how
  they look, followed by **OK** and **Cancel**.
- The Right Dock shows the selected line, Search, and conversation settings.
- The Outliner below the Left Dock tabs lists bookmarks.

In a separate conversation window, the Outliner is on the left. The
selected line, Search, and settings share the right pane.

## The tree

The conversation is a tree under **Root**, with the NPC's lines and the
player's replies. NPC lines are red and start with `[OWNER]` or the
speaker's tag. Player replies are blue. A gray line is a **link**. It stands
for a line elsewhere in the tree, so branches can join and loop without
copied text. Thin **guides** run down from each line's arrow past the lines
under it, to show which line a reply belongs to, even deep in a branch. The
tree marks the selected line across its whole width. It scrolls up and down,
never sideways.

The tree cuts a line that is too long at its right edge with an ellipsis
(…). `[END DIALOGUE]` always stays whole after the ellipsis, and the marks
of the line's scripts follow it. The tree draws each mark whole or not at
all. If there is no room for all of the marks, the tree cuts the words
first. It cuts them down to a third of the tree's width, but to no less than
twelve times the text size. Then the marks go from the right, in the order `if`, `do`,
`journal`, `sound`. The last mark goes first. To read the whole line and the
missing marks, point at a line that is cut or lost a mark. The Text field of
the Node section also shows the line. A deep line is indented only as far as
leaves its words that room, and its guides move with it.

To go to the line that a link stands for, double-click the link, or
right-click it and choose **Go to Linked**. The branches above that line
open.

To edit a line, select it and use the **Data** tab of the Right Dock's
**Node** section (see [a line's Data](#a-lines-data)). There you edit its
**Speaker tag** and **Text**. On NPC lines, the speaker tag is the
conversation's owner or the tag of a creature in the module. The **…** button
edits the text in every language.

Some lines take their text from a talk-table string, as all lines of the
original campaign do. The tree shows that string. The field also shows it in
the talk table's color, with a note under it ("From the talk table (string
1234): …"). If you type in the field, the line says your text instead. Above
the fields, the section counts the line's letters and words and the words of
the file. Where the line shows talk-table text, it counts that text.

These keys work, as in Aurora, while the tree has the keys (see below) or the
pointer is over the editor:

- Ctrl+A adds a line.
- Delete deletes the selected line. On macOS, the delete key (Backspace)
  also deletes it.
- Ctrl+C, Ctrl+X, and Ctrl+V copy, cut, and paste.

Options › Keyboard changes the keys of Add and Delete. Delete deletes only
the line. To delete the whole conversation, choose Delete… in its menu in the
module tree. It asks first.

**The keyboard.** As in Aurora, a conversation's tree gets the keys when you
open it from the module tree or bring its tab to the front. A click in the
editor or in its Right Dock panels also gives the tree the keys, as a click
gives them to the module tree. A thin outline shows this. The tree keeps the
keys until you click another list, point at an area's view, or press Escape.
Escape hands the keys back, as in the module tree. In Aurora, Escape does
nothing there. While the tree has the keys, these keys work as in Aurora's
tree:

| Key | Does |
| --- | --- |
| Up, Down | Selects the line above or below, in tree order. Root is the first line. |
| Right | Opens the selected line's branch. If it is open, goes to its first line. |
| Left | Folds the selected line's branch. If it is folded, or the line has no branch, goes to the line that the selected line is under. |
| Home, End | Selects Root, or the last line shown. |
| Page Up, Page Down | Goes up or down as many lines as the tree has room for. |
| Backspace | Goes to the line that the selected line is under. From a first line, goes to Root. On macOS, Backspace is the delete key and deletes the line. |
| + and − on the keypad | Opens or folds the selected line's branch. The selection stays. |
| * on the keypad | Opens everything under the selected line, including branches folded further down. From Root, opens the whole tree. |
| A letter or a digit | Goes to the next line shown whose row begins with that character, in upper or lower case, and goes round to the top after the last line. The same letter again goes to the next one. |
| Letters typed in quick succession | Goes to the first line shown, from the selected line on, whose row begins with all of them (`gol` finds "Gold, please." past "Goodbye."). After a pause of a second, the letters start over. |
| Ctrl+Up, Ctrl+Down | Scrolls the tree one line up or down. The selection stays. |

Letters match a row's text as the tree shows it, as in Aurora. An NPC line's
row begins with its speaker. So `[` goes to the NPC lines, and `[owner] - g`
goes to the owner's line that begins with G. If speakers are hidden (Options
› Conversation Editor), letters match the line's own text. Root's row is
"Root". A key that you give to a conversation command in Options › Keyboard
belongs to the command, not the tree (for example, Delete Line on Backspace).

The tree scrolls the selected line into sight. While you type in a field (the
line's Text, Find What), the keys belong to the
field. They move its text cursor, and letters, Backspace, and − type there. When Tab takes you on to a button, the tree has the keys
again. A list of choices that Tab reaches (Play animation, Journal) uses the
arrow keys, and the tree's selection stays. The − key above the letters also
folds, and Shift+8 opens everything, like the keypad's − and *. Moonglow
cannot tell these keys apart.

If you fold a branch that holds the selected line (with the arrow or Collapse
All), Moonglow selects the folded line, as Windows' tree does. So the
selection stays in sight.

The header has, from the left, **Add** with its word, then Copy, Cut, Paste,
Paste As Link, and Delete. Next come Move Up and Move Down, then Expand All and
Collapse All, as icons with naming tooltips. At the right are the five
highlights, **Scripts**, **Save As…**, **Export**, **Import Lines…**, and
**Test**, then **OK** and **Cancel**. OK closes the conversation and keeps its
changes. Cancel restores the conversation as it was when you opened it.
Scripts that you created stay in the module. If the editor is too narrow,
the header makes room in this order:

1. Add, Scripts, Save As…, Export, Import Lines…, and Test lose their words.
   Each becomes an icon with a naming tooltip.
2. Commands go into **More**, at the header's end. The left group goes first,
   from its end (Collapse All first). Then the right group goes. Add goes
   last.

OK and Cancel never go into More. The header keeps the window's text size,
whatever size Options › Conversation Editor gives the lines.

| Command | Does |
| --- | --- |
| Add | Adds a reply to the selected line. Under Root or a player line, it is an NPC line. Under an NPC line, it is a player line. |
| Copy, Cut | Copies or cuts the selected line and everything under it. |
| Paste | Pastes the copied lines as new lines under the selected line. The new lines appear when the copied line did, because they keep its **Text Appears When…** script and parameters. |
| Paste As Link | Pastes a link to the copied line under the selected line. The link follows that line, wherever deletes and Undo moved it. The command is off when the line is gone, as after Cut. |
| Move Up and Move Down (Alt+Up, Alt+Down) | Moves the selected line among its parent's lines. The game tries a speaker's lines and lists a player's replies in this order. |
| Delete | Deletes the selected line and everything under it. On a link, deletes only the link. |
| Expand All, Collapse All | Opens or closes the whole tree. |
| Save As… | Saves the conversation under another name (see below). |
| Export | Writes the conversation as plain text, CSV, Twine, or Ink (see below). |
| Import Lines… | Reads back the text of an edited CSV export. |
| Comments, Actions, Quests, Animations, Sounds | Highlights the lines that have a comment, an action script, a journal update, an animation, or a sound. |
| Scripts | Shows the condition, action, journal update, and sound of each line. |
| Test | Plays the conversation through (see below). Test is also on the Node section's bar. |

**Scripts** is on by default. Each line then names what it does, besides its
text, as `if c_has_key` (its Text Appears When…), `do a_give_gold` (its
Actions Taken), `journal q_rats 20`, and `sound vs_hello`.

**Dragging** a line onto another line moves it there:

- Onto a line of the other kind (a player's line onto an NPC's line), it goes
  under that line.
- Onto a line of the same kind, it goes above that line, so it changes place
  and parent in one step.

A frame, or a line above, shows which will happen. Ctrl + drag (Cmd on macOS)
links the line instead. Lines move only where they fit. An NPC line goes
under a player line or Root, and a player line goes under an NPC line.

**Right-click** a line for Cut, Copy, Paste, Paste As Link, Add, Bookmark, and
Delete on that line. A link also has Go to Linked, which comes first. The keys
of Cut, Copy, Paste, Add, Bookmark, and Delete are at the right of their rows.
Options › Conversation Editor sets which way Paste As Link and Ctrl + drag
link, and whether a new line first asks for its text in a popup.

**The Right Dock.** When a conversation is in front, the Right Dock holds its
**Node** section and, under it, the **Conversation** panel, whose header shows
the file's word count. The Node section has the tabs **Data** and **Search**,
with **Bookmark** and **Test** at the end of their bar. Drag the line between
the section and the panel to share the height. If the window is narrower than
1400 points, the three are tabs of one bar.

The dock follows the conversation in front and stays while its group has the
focus. A conversation in a window of its own has these panels in its right
pane and leaves the main window's Right Dock as it was. Each panel scrolls
where it needs to, and takes the editor's text size (Options › Conversation
Editor). A field that you type in belongs to its line. If you choose another
line, the first keeps what you typed.

**Search**, the Node section's tab, finds the text in **Find What** when you
click **Find**. It searches this conversation, or every conversation in the
module with **All Files in Module**. **Match Case** and **Match Whole Word
Only** narrow the search. Without Match Case, the search ignores accents as
well as case, so `arbol` finds `Árbol`. **Replace All** puts the **Replace
With** text in place of each match. With the pointer over the editor, Ctrl+F
(or Ctrl+R) brings Search to the front and unfolds a folded Right Dock. F3
finds again from the conversation or the Find What field, as in Aurora.

## Bookmarks

**Bookmark** sets or removes a bookmark on the chosen line. It is at the end
of the Node section's bar and in the line's right-click menu. F5 does the same
while the tree has the keys or the pointer is over the editor. F5 is Toggle
Bookmark in the Conversation Editor group of Options › Keyboard, and it is
also the script editor's key. The Command Palette's Toggle Bookmark does the
same.

**Ctrl+F2** goes to the next bookmark after the chosen line, and
**Ctrl+Shift+F2** to the one before. Both follow the Outliner's order and go
round from the last to the first. From a line without a bookmark, they start
at the first or the last. In Options they are Next Bookmark and Previous
Bookmark, in the same group.

When a conversation is in front, the **Outliner** under the Left Dock's tabs
names it and lists its bookmarks in a **Bookmarks** group with their count.
Each row shows the line's kind, number, and start of its text
(`Entry 40: Welcome, <FullName>. I r…`). Rows are in the order in which you set
the bookmarks. A click on a row goes to its line in the tree, opens the lines
above it, and gives the list the keys:

- Up and Down go from row to row.
- Page Up, Page Down, Home, and End work as in the other lists.
- Right and Left open and close the group. Left from a row goes to the group.
- Enter goes to the line. On the group's row, Enter opens or closes the group.
- Letters go to the bookmark whose line begins with them.
- Escape hands the keys back.

While the list has the keys, the conversation's keys (Delete, Ctrl+A, and the
rest) do nothing with the pointer over the tree. A click in the tree gives the
keys back to it. F6 comes to the list, as to the other panels of the Left Dock.
With no bookmarks, the group shows 0 and has no arrow. A bookmark set on a
link's row is on the line that the link goes to.

Bookmarks, their rows, and folded branches stay with their lines when a delete
renumbers later lines. A bookmark on a deleted line goes, and Undo brings it
back. They also stay with their lines when something else changes the
conversation, such as a plugin or a change to the file outside Moonglow.
Moonglow then finds them by their text, speaker, and the lines above them. If
it cannot, that bookmark or folded branch goes, and the debug log says which.

The list follows the conversation in front, and Moonglow keeps it with the
conversation's other state when you open the module again. Drag the line over
the Outliner to give it the room that you like. Beside a conversation,
Moonglow keeps this room apart from the room beside an area.

A conversation in a window of its own has its Outliner at the window's left.
The main window's Outliner stays with the editor docked in front there. Where
the screen has room, a new window opens that much wider. If the window is too
narrow for the Outliner beside the conversation's own room, the Outliner folds
to a strip at the left of the tree, under the header. So the header keeps its
commands. The strip's icon opens the bookmarks over the tree and closes them.
Drag the pane's edge to share the window.

## The Status Bar

When a conversation is in front, the Status Bar names the ways to use the
tree. They are **Drag** Move line, **Ctrl + Drag** Link (Cmd on macOS), and
**Double Click** Go to linked. The conversation takes the keys when its tree
has them. It also takes them when the pointer is over the editor, no other list
holds the keys, and you are not typing in a field. While it takes the keys, the bar
adds these hints, in this order:

1. **Ctrl + A** Add and **Alt + Up** Move up (Option on macOS).
2. **\*** Open branch, only while the tree itself has the keys.
3. **Ctrl + F** Find.
4. **F5** Bookmark, if a line is selected.

The keys of Add, Find, and Bookmark are those bound in Options › Keyboard, and
the hint shows a changed key. A command with no key has no hint. At its right,
the bar counts the conversation's words as the file counts them. While a menu
or dialog is open, the hints go and the count stays. If the bar has no room
for all hints, they go from the last, as other items make room. A conversation
in a window of its own leaves the main window's Status Bar to the editor
docked in front.

## Testing a conversation

**Test** opens the Conversation Test window, which plays the conversation as
the game does. The NPC says the first of its lines whose condition passes. The
player gets the replies whose conditions pass, with numbers.

- **Conditions:** Moonglow cannot run scripts, so each condition counts as
  TRUE until you click it to make it FALSE. Lines that the test passes over
  show as not said or as hidden.
- **What happens:** The window lists each line's actions and journal updates,
  and a transcript keeps what was said. **< Back** goes back one turn, and
  **Done** closes the window. Drag its edges or corners to make it larger. The
  transcript takes the room.

(Aurora's Test shows every line, whatever its condition.)

## A line's Data

The **Data** tab of the Node section shows the chosen line in sections, on one
scroll. Each field has a row with its label at the left. If the panel is too
narrow, including for the editor's larger text, the label is over the field.

- **Text** has the speaker's tag and the text, with its **…** button (every
  language) and **Token…**. A talk-table string shows in the field, in the
  talk table's color, and under the field. If Options › Language › Put text
  typed into the talk table is on, text that you type
  goes into the module's custom talk table as a line of its own. This applies to text typed
  here, and to text typed in Input Text when you add the line. The
  conversation's line names the talk table's line. Undo takes back both
  (see [Text typed into the talk table](03-modules.md#text-typed-into-the-talk-table)).
- **Text Appears When…** is the script that decides whether the game offers the
  line. It returns TRUE or FALSE. The section has its parameters and a preview
  of its source with numbered lines. Use [Quick Scripts](#quick-scripts)
  for a first visit or a player race. Use the [Script Wizard…](#the-script-wizard)
  to combine conditions. A script or sound field shows all 16 characters
  of a name, with the label above it if necessary.
- **Actions Taken** is the script that runs when the line is spoken, with its
  parameters, preview, and own Script Wizard….
- **Parameter sets** save typing when you reuse scripts with the same
  parameters. Both sections have them on the **Parameters** row. There **+**
  adds a parameter, and there are **Add Set** and the **…** menu (Save Set…,
  Copy Set, Paste Set, and Save to File…).
  - **Save Set…** keeps the script and parameters under a name. Type it in
    place, and press Enter. If a set of that name exists, the new set replaces
    it, and the row says so.
  - **Save to File…** saves them as a set file (`.params.json`) in a place you
    choose, to share it or keep it beside a module.
  - **Add Set** adds a set to the line (or link) shown. Choose a saved set by
    name. With the pointer on a name, the menu shows the set's script and
    parameters. **Add from File…** adds one or several set files. The set's
    parameters join those there. A parameter of the same name takes the set's
    value, and the others stay. A set saved with a script puts it in the Script
    field, and one saved without leaves the field as it is. One **Undo** takes
    back the whole set, script and parameters.
  - **Copy Set** puts the script and parameters on the clipboard as the text of
    a set file, without keeping a set. **Paste Set** on another line or link,
    in this or another conversation or module, adds them as **Add Set** adds a
    saved set, with one Undo. You can also paste what you copied into a message
    to another builder, and paste it back from one. If the clipboard text is
    not a set, the log says so, and nothing changes.
  - **Manage Sets…** and **Open Sets Folder** are in the menu of Add Set. They
    work as those of the [Variables window](05-blueprints.md) do. In the
    Parameter Sets window, you rename or delete a saved set. **Undo Delete**
    puts the last deleted set back.
  - Saved sets are small JSON files, `NAME.params.json`, in the
    `parameter-sets` folder of Moonglow's data folder (see [where Moonglow keeps its files](13-troubleshooting.md#where-moonglow-keeps-its-files)). You can copy
    them in, share them, or write them by hand:
    `{ "script": "ttc_c_skillcheck", "parameters": [ { "name": "CHECK", "value": "12" }, { "name": "DC", "value": "1" } ] }`.
    `script` is optional. Values are text, like the game's parameters, and
    Moonglow reads an unquoted number as its text. A file that is not a set
    shows as "NAME (not a set)". Point at it to see what is wrong.
- **Other Actions** has the speaker's animation (**Play animation**) and sound
  (**Play sound**, with **Play** to hear it), and the journal entry that the
  line sets (**Journal**, a quest and an entry).
- **Comments** holds notes for the builder. On a link, it holds the link's own
  notes.

The **Conversation** panel holds the conversation's own settings, which Aurora
calls Current File. These are the scripts that run when the conversation ends
normally or is aborted, and whether the camera may zoom in.

**Tokens** (`<FirstName>`, `<Class>`, custom tokens…) go into the text from
**Token…**. The game replaces them when the line is spoken. Token… lists the
tokens of the language you edit (Options › Language). A language can have its
own (Polish has many that English does not). In the **…** window for several
languages, each row has its own **Token…**, and its list resizes with the
window. A token goes in where the caret was last, replacing selected text. If
the caret was never in the text, it goes at the end.

## Saving a conversation under another name

**Save As…** makes a copy of the open conversation under a name you give, for
example to change it for a copy of a creature. The name field starts with the
conversation's name, selected, so you can type over it. A name has at most 16
characters. Moonglow makes letters lower case and leaves out spaces, as for
every resource name.

- The copy has the conversation as you see it, with your changes.
- The editor then shows the copy.
- The original loses the changes made since you opened it, as with **Cancel**.
  If you saved the module while it was open, it stays as saved.
- If a conversation of the new name exists, the window says so, and **Save**
  replaces it.

It is one step that you can undo. Undo takes the editor back to the original,
and Redo to the copy. To copy a conversation that is not open, use **Edit
Copy…** in the [module tree](02-main-window.md#the-module-tree). Then set the
copy as the creature's conversation on its Properties page.

## Writing conversations elsewhere

**Export** writes the conversation in other formats:

- **Plain text** is a readable script for proofreading or review.
- **CSV** has one row per line (`E3` is an NPC line, `R5` a reply) with its
  speaker, text, condition, action, and comment. The condition and action
  include their script parameters, written as in Twine and Ink below
  (`c_has item=gold`). There is a column for each other language that the
  lines have text in (`text_fr`, `text_de`, `text_it`, `text_es`, `text_pl`).
  A feminine text has its own column (`text_fr_f`, and `text_en_f` for
  English). A language chosen in Options › Language has a column even with no
  text, ready for translation. Moonglow also reads a column that you add by its
  name. Edit the text in a spreadsheet, or have it translated. Then **Import
  Lines…** reads back the speakers, texts, and comments of the lines named in
  the file, as one undoable step. An empty language cell removes that
  language's text from the line. Lines with talk-table text show as empty.
- **Twine** (Twee 3, for Twine 2 or Tweego) and **Ink** (for Inky) write the
  conversation as a branching story.

To export several conversations at once, choose them in the module tree (Ctrl
or Shift and a click), right-click one, and choose **Export › Export as Ink**
(or **Twine**, **Text**, **CSV**). Each goes into a folder you choose, in a
file with its name (`gate.ink`), written as this Export writes it. An open
conversation is written as it is in the editor (see [the module tree](02-main-window.md#the-module-tree)). From the [command line](11-command-line.md), `mg dialog-export MODULE A.dlg B.dlg --to FOLDER --format ink`
(or `--all`) does the same.

**File › Import Conversation** reads a Twine (`.twee`) or Ink (`.ink`) story
as a new conversation with the file's name, so you can write dialogue in those
tools. This is the mapping:

- **NPC lines** are passages (Twine) or knots (Ink). Tags give a line's
  speaker, action, journal update, and sound (`speaker:TAG`, `do:a_script`,
  `journal:q_rats:20`, `sound:vs_hello`). In Ink, a tag goes on its own line,
  as `# do:a_script`.
- **Other Actions and the comment** are also tags, on NPC lines or replies
  (`anim:talk-forceful`, `delay:500`, `comment:Asked about the sword`). The
  animation in `anim:talk-forceful` is named as Other Actions names it, in lower
  case with `-` for spaces, or by number. Moonglow escapes comment characters
  that Ink or Twine reads as syntax, as for parameters (below). Twine passage
  tags cannot hold a space, so there Moonglow also escapes a comment's spaces
  (`comment:Asked%20about%20the%20sword`). In a Twine reply, these tags go in
  braces, as the action does (`[[Bye. {anim bow} {comment Leaves for good}->END]]`).
  An animation that plays once has `loop:0` beside it, and its line has
  `AnimLoop` at 0. Neither Moonglow's Other Actions nor Aurora's shows
  `AnimLoop`.
- **The conversation's own settings** (Current File) are the scripts that run
  when it ends and when
  it is aborted. Where they are not Aurora's own, they also include the delays
  before NPC lines and replies, and the camera kept from zooming in.
  - In Ink, they are tags before the first knot (`# end:gate_done`,
    `# abort:gate_done`, `# delay-entry:500`, `# delay-reply:500`,
    `# zoom:no`). Nothing after the colon means no script.
  - In Twine, they are a Moonglow object in the story's data,
    `"moonglow": {"end":"gate_done","abort":"gate_done"}` (and
    `"delay-entry"`, `"delay-reply"`, `"zoom"`). Twine drops this object when
    it exports the story, so Moonglow also writes a copy in the story
    stylesheet. Keep the `/* Moonglow settings ... */` comment there. If you
    edit the Twee file by hand, Moonglow reads the `StoryData` object first
    and uses the comment only if the object is missing.
  - A story with none of them, such as one written in Twine or Inky, gets
    Aurora's settings (`nw_walk_wp` for both scripts). If
    `mg dialog-import --force` replaces a conversation with the story, that conversation keeps
    its settings.
- **Player replies** are the links of a passage or the choices of a knot. They
  lead to the next NPC line or to `END`.
  - In Twine, `[[Who are you? {if c_curious} {do a_note}->E5]]`.
  - In Ink, `+ {c_curious} [Who are you?] # do:a_note -> E5`. Declare the
    condition with `VAR c_curious = true`. Tags go before the divert, as Inky
    wants, but Moonglow also reads the other order.
  - An empty reply is `(Continue)`.
- **Several NPC lines to choose from** play the first line whose condition
  passes.
  - In Twine, a passage with the tag `npc-choice` has the links
    `[[if c_seen->E2]]` and `[[otherwise->E3]]`.
  - In Ink, a knot has conditional diverts, `{c_seen: -> E2}` then `-> E3`.
- **A passage or knot reached twice** becomes a link.
- **Script parameters** (read with `GetScriptParam`) follow the script's name
  as `name=value`, separated by spaces. Quote a name or value that has a space
  or is empty (`do:a_give item="gold coins" count=5`, `{if c_has item=gold}`).
  - In Ink, a condition's parameters are a tag that names the condition,
    `+ {c_has} [Here it is.] # if:c_has item=gold -> E4`. Before a conditional
    divert, the tag is on its own line just above it (`# if:c_seen times=2`,
    then `{c_seen: -> E2}`).
  - In Twine, the parameters go in a reply's braces and in an `npc-choice` link
    (`[[if c_seen times=2->E2]]`). Passage tags cannot hold a space, so an NPC
    line's action takes parameters like a web address
    (`do:a_give?item=gold%20coins&count=5`).
  - Moonglow writes `%`, `"`, `\`, line breaks, and the characters that Ink or
    Twine reads as syntax (`# / { } [ ] | < >`) as `%` and their hexadecimal
    code (`"` is `%22`, `#` is `%23`). The story stays valid Ink and Twine.

Moonglow escapes exported text that the format would read as syntax. Twine gets
HTML character references, which story formats show as characters. Ink gets
backslashes, and a blank line is `//`. Only English text goes to Twine and Ink,
because a passage holds one text. CSV carries the other languages. Every
conversation that the game and its modules ship plays the same after a round
trip through Twine or Ink. Moonglow refuses Ink beyond this subset (stitches,
gathers, logic) and gives the line number.

## Quick Scripts

Select a greeting, reply, or link in the tree. On the **Data** tab, go to
**Text Appears When… › Quick Scripts**. The script field and parameter
list must be empty.

- **First Conversation** shows the line only on a player character's
  first visit with this conversation's owner. A canceled visit counts. Put
  the first greeting above other one-line greetings and add a greeting
  below it for return visits. If a one-line greeting plays before the
  game checks this condition, the end script cannot identify the player
  to record that visit.
- Under **Player Race**, choose a race from the module's list. Choose
  **Elf**, for example, to offer the line only to elves.

Moonglow writes, compiles, and assigns the script in one step. **Edit**
opens the source. To remove the scripts and their assignments, choose
**Undo** right away. **Cancel** restores the conversation and leaves the
scripts available to other conversations.

**First Conversation** also sets **Normal end** and **Aborted**. It keeps
the default `nw_walk_wp` behavior where you used it. If either field has
a custom script, this choice is unavailable. The race choices still work.
If you copy a conversation with its scripts, both copies share the same
record of visits for that owner.

## The Script Wizard

**Script Wizard…**, in Text Appears When… or Actions Taken, writes a script
without typing. Check the conditions to test or the things to do:

- Conditions are items the player carries, skill checks, local variables, class
  and level, race, gender, alignment, abilities, feats, skills, and a random
  chance.
- Things to do are to give or take items, gold, and experience, set local
  variables, change a faction, open a store, and others.

Fill in a page for each, and name the script. **Finish** writes, compiles, and
sets it on the line, as one undoable step. The script belongs to the module
like any other. To change it, open it in the script editor.

The wizard's left side shows a **step list** ("Step N of M") with Choose, one
step for each condition or action page, and Name. Done steps have a check, the
current step is highlighted, and later steps are dimmer. Pages that you did not
check on the first page show as off, so the list never changes length. If the
window is too narrow for both, it leaves out the list.

Each page has a **page bar** (an icon and the page's question) where a heading
was. The footer holds **< Back**, **Next >** (the main button), **Finish**, and
**Cancel**. On the last page, **Finish** is the main button, **Next >** is off,
and **Start the script editor** is in the window's body. **Finish** is off
while the name is not a ResRef. **Enter** presses the main button when it is
enabled, even from a text field. **Escape** is Cancel. The window opens at 720
by 500, and you can resize it down to 560 by 420.

The conversation stays live behind the wizard. If lines are deleted or put back
meanwhile, Finish still sets the script on the
line that the wizard was opened for, wherever that line is now.
If that line is gone, Finish writes nothing, the log says so, and the wizard
stays open with your choices. Undo the change and finish again, or cancel.

A gold or experience amount is a whole number from 1 to 2,147,483,647, the most
a script's integer holds. Anything else gives or takes nothing. A float
variable's value is a number. The wizard does not take `nan`, `inf`, or numbers
past what a float holds.

## Backups

While an open conversation has unsaved changes, Moonglow backs it up as
`<name>.bak` every 5 minutes, as Aurora does (Options › Conversation Editor).
Backups go in a `conversation-backups/<module>` folder in Moonglow's data
folder (see
[Troubleshooting](13-troubleshooting.md#where-moonglow-keeps-its-files)). With
no data folder, Moonglow writes none. Moonglow's recovery copies (see
[Modules](03-modules.md)) also keep the whole module safe.
