---
type: Manual Page
title: Conversations
description: Conversations - the editor's header and tree, a line's Data and the Search in the Right Dock's Node section, the Conversation panel, the bookmarks in the Outliner, the Status Bar's hints, the Conversation Test, writing conversations elsewhere, the Script Wizard and backups.
tags: [manual, conversations]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T05:23:49Z }
---

# Conversations

**Tools › New Conversation** makes a conversation (`.dlg`). To open a
conversation in the **Conversation Editor**, double-click it in the module
tree. The editor has these parts:

- The header is over the tree. The header holds the
  commands that you use on the lines, then the commands that set how the
  lines look, and then OK and Cancel.
- The tree is under the header.
- The Right Dock beside the editor shows the line chosen, the
  conversation's Search, and the conversation's own settings. If the
  conversation is in a window of its own, these are in the window's right
  pane.
- The Outliner under the Left Dock's tabs shows the conversation's
  bookmarks. If the conversation is in a window of its own, the Outliner
  is at the window's left.

## The tree

The conversation is a tree under **Root**. The tree holds the NPC's lines
and the player's replies. The NPC's lines are red, and each starts with
`[OWNER]` or with the speaker's tag. The player's replies are blue. A gray
line is a **link**. A link stands for a line elsewhere in the tree. Thus
branches can join and loop, and you do not copy text. Thin **guides** run
down from the arrow of each line, past the lines under it. Thus you can
see which line a reply belongs to, also deep in a branch. The tree marks
the selected line across its whole width. The tree scrolls up and down.
It never scrolls sideways.

If a line is too long for the tree, the tree cuts the line at its right
edge with an ellipsis (…). `[END DIALOGUE]` always stays whole after the
ellipsis. The marks of the line's scripts follow it. The tree draws each
mark whole, or it does not draw the mark at all. If there is no room for
all of them, the tree cuts the words first. It cuts them down to a third
of the tree's width, but to no less than twelve times the size of the
text. Then the marks go, from the right, in this order: `if`, `do`,
`journal`, `sound`. The last mark goes first. To read the whole line and
the marks that have no room, point at a line that is cut, or at a line
that lost a mark. The Text field of the Node section also shows the line.
A line deep in a branch is indented no further than leaves its words that
room. Its guides move with it.

To go to the line that a link stands for, double-click the link. You can
also right-click the link and choose **Go to Linked**. The branches above
that line open. To edit a line, select it. You edit it in the Right
Dock's **Node** section, on its **Data** tab (see [a line's
Data](#a-lines-data)). There you edit its **Speaker tag** and its
**Text**. On NPC lines, the speaker tag is the conversation's owner, or a
creature in the module, given by its tag. The **…** button edits the text
in every language. The text of some lines is a talk-table string. All the
lines of the original campaign are such lines. Such a line shows that
string in the tree. It also shows the string in the field itself, in the
talk table's color, and under the field ("From the talk table (string
1234): …"). If you type text in the field, the line says the typed text
instead. Above the fields, the section counts the line's letters and
words, and the words of the file. Where the line shows the talk table's
text, the section counts the talk table's text.

These keys work while the tree has the keys (see below), or while the
pointer is over the editor. They work as in Aurora:

- Ctrl+A adds a line.
- Delete deletes the selected line. On macOS, the delete key, which is
  Backspace, also deletes it.
- Ctrl+C, Ctrl+X, and Ctrl+V copy, cut, and paste.

Options › Keyboard changes the keys of Add and Delete. Delete deletes only
the line. To delete the whole conversation, use the module tree: the
conversation's menu there has Delete…, which asks first.

**The keyboard.** When you open a conversation, its tree gets the keys,
as in Aurora. This occurs when you open it from the module tree, and when
you bring its tab to the front. A click in the editor, or in its panels in
the Right Dock, also gives the tree the keys, as a click gives them to the
module tree. A thin outline shows that the tree has the keys. The tree
keeps the keys until you click another list, point at an area's view, or
press Escape. In Aurora, Escape does nothing there. In Moonglow, Escape
hands the keys back, as in the module tree. While the tree has the keys,
these keys work as in Aurora's tree:

| Key | Does |
| --- | --- |
| Up, Down | Selects the line above or below, in the order that the tree shows them. Root is the first line. |
| Right | Opens the branch of the selected line. If the branch is open, goes to its first line. |
| Left | Folds the branch of the selected line. If the branch is folded, or if the line has no branch, goes to the line that the selected line is under. |
| Home, End | Selects Root, or the last line shown. |
| Page Up, Page Down | Goes up or down by as many lines as the tree has room for. |
| Backspace | Goes to the line that the selected line is under. From a first line, goes to Root. On macOS, Backspace is the delete key, and it deletes the line. |
| + and − on the keypad | Opens or folds the branch of the selected line. The selection stays. |
| * on the keypad | Opens everything under the selected line, also the branches that are folded further down. From Root, opens the whole tree. |
| A letter or a digit | Goes to the next line shown whose row begins with that character, in upper or lower case. After the last line, goes round to the top. The same letter again goes on to the next line. |
| Letters typed in quick succession | Goes to the first line shown, from the selected line on, whose row begins with all of the letters (`gol` finds "Gold, please." past "Goodbye."). After a pause of a second, the letters start over. |
| Ctrl+Up, Ctrl+Down | Scrolls the tree one line up or down. The selection stays. |

Letters find a row by its text as the tree shows it, as Aurora's letters
do. The row of an NPC line begins with its speaker. Thus `[` goes to the
NPC lines, and `[owner] - g` goes to the owner's line that begins with G.
If the speakers are hidden (Options › Conversation Editor), letters find a
row by the line's own text. The text of Root's row is "Root". If you give
a key to one of the conversation's commands in Options › Keyboard, the key
belongs to the command, not to the tree. An example is Delete Line on
Backspace.

The tree scrolls the selected line into sight. While you type in a field
(the line's Text, Find What), the keys belong to the field. They move its
text cursor, and letters, Backspace, and − type in the field. When Tab
takes you on from the field to a button, the keys belong to the tree
again. A list of choices that Tab reaches (Play animation, Journal) keeps
the arrow keys. The arrow keys choose in that list, and the tree's
selection stays. The − key above the letters also folds, as the keypad's
− does. Shift+8 opens everything, as the keypad's * does. Moonglow cannot
tell these keys apart.

A line in a branch can be selected while you fold that branch, with the
arrow before the branch's line or with Collapse All. Then Moonglow selects
the line that you folded, as Windows' tree does. Thus the selection stays
in sight.

At its left, the header has **Add** with its word. Then it has Copy, Cut,
Paste, Paste As Link, and Delete, then Move Up and Move Down, and then
Expand All and Collapse All, as icons. The tooltip of each icon names it.
At its right, the header has the five highlights, **Scripts**,
**Save As…**, **Export**, **Import Lines…**, and **Test**. At its end, the header has
**OK** and **Cancel**. OK closes the conversation and keeps its changes.
Cancel sets back what changed since you opened the conversation, as one
Undo step. If the editor is too narrow for all of the commands, the
header makes room in this order:

1. Add, Scripts, Save As…, Export, Import Lines…, and Test lose their words. Each
   becomes an icon, and its tooltip names it.
2. Then the commands go into **More**, at the header's end. The commands
   of the left group go first, from the group's end (Collapse All first).
   Then the commands of the right group go. Add goes last of all.

OK and Cancel never go into More. The header keeps the window's text
size, whatever text size Options › Conversation Editor gives the lines.

| Command | Does |
| --- | --- |
| Add | Adds a reply to the selected line. Under Root or under a player line, the reply is an NPC line. Under an NPC line, the reply is a player line. |
| Copy, Cut | Copies or cuts the selected line and everything under it. |
| Paste | Pastes the copied lines as new lines under the selected line. The new lines appear when the copied line did: they keep its **Text Appears When…** script and its parameters. |
| Paste As Link | Pastes a link to the copied line under the selected line. The link goes to the line that you copied, wherever deletes and Undo moved that line since. The command is off when that line is gone, as after Cut. |
| Move Up and Move Down (Alt+Up, Alt+Down) | Moves the selected line up or down among the lines of its parent. This order is the order in which the game tries a speaker's lines. It is also the order in which the game lists a player's replies. |
| Delete | Deletes the selected line and everything under it. On a link, deletes only the link. |
| Expand All, Collapse All | Opens or closes the whole tree. |
| Save As… | Saves the conversation under another name (see below). |
| Export | Writes the conversation as plain text, CSV, Twine, or Ink (see below). |
| Import Lines… | Reads back the text of an edited CSV export. |
| Comments, Actions, Quests, Animations, Sounds | Highlights the lines that have a comment, an action script, a journal update, an animation, or a sound. |
| Scripts | Shows the condition, action, journal update, and sound of each line. |
| Test | Plays the conversation through (see below). Test is also on the Node section's bar. |

**Scripts** is on by default. While it is on, each line names what it does
in addition to its text: `if c_has_key` (its Text Appears When…),
`do a_give_gold` (its Actions Taken), `journal q_rats 20`, and
`sound vs_hello`.

**Dragging** a line onto another line moves it there:

- If the other line is of the other kind, the dragged line goes under it.
  An example is a player's line under an NPC's line.
- If the other line is of the same kind, the dragged line goes above it.
  Thus a line changes its place and its parent in one step.

A frame, or a line above, shows which of the two it will be. Ctrl + drag
(Cmd on macOS) links the line instead. Lines move only where they fit: an
NPC line goes under a player line or under Root, and a player line goes
under an NPC line. **Right-click** a line for Cut, Copy, Paste, Paste As
Link, Add, Bookmark, and Delete on that line. A link also has Go to
Linked, which is first. The keys of Cut, Copy, Paste, Add, Bookmark, and
Delete are at the right of their rows. Options › Conversation Editor sets
which way Paste As Link and Ctrl + drag link. It also sets whether a new
line first asks for its text in a popup.

**The Right Dock.** When a conversation is in front, the Right Dock beside
it holds the conversation's **Node** section. The Node section has the
tabs **Data** and **Search**, with **Bookmark** and **Test** at the end of
their bar. Under the Node section is the **Conversation** panel, with the
file's word count in its header. To share the dock's height between them
as you like, drag the line between them. If the window is narrower than
1400 points, the three are tabs of one bar. The dock stays while the
conversation's group has the focus. The dock follows the conversation that
is in front. A conversation in a window of its own has the same panels in
its window's right pane. It leaves the main window's Right Dock as it was.
Each panel scrolls where it has more to show than its room. Each panel
takes the editor's text size (Options › Conversation Editor), as the lines
do. A field that you type in belongs to its line. If you choose another
line, the first line keeps what you typed.

**Search** is the Node section's tab. It finds the text in **Find What**
when you click **Find**. It searches this conversation. With **All Files
in Module**, it searches every conversation in the module. **Match Case**
and **Match Whole Word Only** narrow the search. Without Match Case, the
search ignores accents as it ignores case, so `arbol` finds `Árbol`.
**Replace All** puts the text of **Replace With** in the place of each
match. With the pointer over the editor, Ctrl+F (or Ctrl+R) brings Search
to the front. If the Right Dock was folded, it unfolds. F3 finds again,
as in Aurora. F3 works from the conversation and from Search's Find What
field.

## Bookmarks

**Bookmark** puts a bookmark on the line chosen, or takes the bookmark
off. Bookmark is at the end of the Node section's bar and in a line's
right-click menu. F5 does the same while the tree has the keys or while
the pointer is over the editor. F5 is Toggle Bookmark in the Conversation
Editor group of Options › Keyboard, and it is the script editor's key.
The Command Palette's Toggle Bookmark also does the same. **Ctrl+F2**
goes to the next bookmark after the line chosen. **Ctrl+Shift+F2** goes
to the bookmark before it. Both go in the order of the bookmarks in the
Outliner, and round from the last to the first. If the line chosen has no
bookmark, they start from the first or the last. These commands are Next
Bookmark and Previous Bookmark, in the same group of Options.

When a conversation is in front, the **Outliner** under the Left Dock's
tabs names the conversation. It lists the conversation's bookmarks in a
**Bookmarks** group, with their count beside the group. Each row shows
the line's kind and number and the start of its text
(`Entry 40: Welcome, <FullName>. I r…`). The rows are in the order in
which you set the bookmarks. A click on a row goes to its line in the
tree, and opens the lines above that line. The click also gives the list
the keys:

- Up and Down go from row to row.
- Page Up, Page Down, Home, and End work as in the other lists.
- Right and Left open and close the group. Left from a row goes to the
  group.
- Enter goes to the line. On the group's row, Enter opens or closes the
  group.
- Letters go to the bookmark whose line begins with them.
- Escape hands the keys back.

While the list has the keys, the conversation's own keys (Delete, Ctrl+A,
and the rest) do nothing with the pointer over the tree. A click in the
tree gives the keys back to the tree. F6 comes to the list, as it comes
to the other panels of the Left Dock. If there are no bookmarks, the
group shows 0 and has no arrow. If you set a bookmark on a link's row,
the bookmark is on the line that the link goes to.

Bookmarks, their rows, and folded branches stay with their lines when a
delete gives new numbers to the lines after it. A bookmark on a deleted
line goes, and Undo brings it back. They also stay with their lines when
something else changes the conversation, for example a plugin, or a
change to the file outside Moonglow. Then Moonglow finds them again by
their text, their speaker, and the lines above them. If Moonglow cannot find the line of a bookmark or a folded branch, that bookmark or folded branch goes, and the debug log says which. The list follows the conversation in front. Moonglow
keeps the list with the conversation's other state when you open the
module again. Drag the line over the Outliner to give the Outliner the
room that you like. Beside a conversation, Moonglow keeps this room apart
from the room beside an area.

A conversation in a window of its own has its Outliner at the window's
left. The main window's Outliner stays with the editor that is docked in
front there. Where the screen has the room, a new window opens that much
wider. If the window is too narrow for the Outliner beside the
conversation's own room, the Outliner folds to a strip. The strip is at
the left of the tree, under the header. Thus the header keeps its
commands. The strip's icon opens the bookmarks over the tree, and closes
them again. To share the window as you like, drag the pane's edge.

## The Status Bar

When a conversation is in front, the Status Bar names the ways to use the
tree: **Drag** Move line, **Ctrl + Drag** Link (Cmd on macOS), and
**Double Click** Go to linked. The conversation takes the keys when its
tree has them. It also takes them when the pointer is over the editor, no
other list holds the keys, and you are not typing in a field. While the
conversation takes the keys, the bar adds **Ctrl + A** Add and **Alt +
Up** Move up (Option on macOS). While the tree itself has the keys, the
bar adds **\*** Open branch. Then the bar adds **Ctrl + F** Find. Last,
if a line is selected, the bar adds **F5** Bookmark. The keys of Add,
Find, and Bookmark are the keys that Options › Keyboard binds. If you
change a key, the hint shows the changed key. A command with no key has
no hint. At its right, the bar counts the conversation's words, as the
file counts them. While a menu or a dialog is open, the hints go, and the
count stays. If the bar has no room for all of the hints, the hints go
from the last, in the same way as the bar makes room for anything else. A
conversation in a window of its own leaves the main window's Status Bar to
the editor that is docked in front.

## Testing a conversation

**Test** opens the Conversation Test window. Test is at the header's
right and on the Node section's bar. The window plays the conversation as
the game does. The NPC says the first of its lines whose condition
passes. The player gets the replies whose conditions pass, with numbers.
- **Conditions:** Moonglow cannot run the scripts. Thus each condition
  counts as TRUE until you click it to make it FALSE. Lines that the test
  passes over show as not said or as hidden.
- **What happens:** The window lists the actions and journal updates of
  each line. A transcript keeps what was said. **< Back** goes back one
  turn, and **Done** closes the window. To make the window larger, drag
  its edges or corners. The transcript takes the room.

(Aurora's Test shows every line, whatever its condition.)

## A line's Data

The **Data** tab of the Node section shows the line chosen in sections,
on one scroll. Each field has a row, with its label at its left. If the panel is too narrow, the label is over the field. This includes a panel that is too narrow for the editor's larger text.

- **Text**: This section has the speaker's tag and the text. The text has
  its **…** button (every language) and **Token…**. If the text is a
  talk-table string, the section shows the string in the field, in the
  talk table's color, and under the field. If Options › Language › Put
  text typed into the talk table is on, text that you type goes into the
  module's custom talk table as a line of its own. This applies to text
  typed here, and to text typed in Input Text when you add the line. The
  conversation's line names the talk table's line. Undo takes back both
  (see [Text typed into the talk
  table](03-modules.md#text-typed-into-the-talk-table)).
- **Text Appears When…**: This is the script that decides whether the
  game offers the line. The script returns TRUE or FALSE. The section
  also has the script's parameters and a preview of its source, with its
  lines numbered. **Script Wizard…**, at the section's heading, writes
  such a script from a few choices. A script field or a sound field
  always shows a name of 16 characters whole. If the panel does not have
  the room beside the field's label, the label stands over the field.
- **Actions Taken**: This is the script that runs when the line is
  spoken, with its parameters and its preview. This section also has its
  own Script Wizard….
- **Parameter sets** save typing where you use the same scripts with the
  same parameters again and again. They are in both of those sections,
  on the **Parameters** row. On that row, **+** adds a parameter. The row
  also has **Add Set** and the **…** menu. The **…** menu has Save Set…,
  Copy Set, Paste Set, and Save to File….
  - **Save Set…** keeps the script and its parameters under a name. You
    type the name in place, and Enter saves the set. If a set of that
    name is kept already, the new set replaces it, and the row says so.
  - **Save to File…** saves the script and its parameters as a set file
    (`.params.json`), in a place that you choose. Use it to share a set,
    or to keep a set beside a module.
  - **Add Set** adds a set to the line (or link) shown. You can choose a
    saved set by its name. With the pointer resting on a name, the menu
    shows the set's script and parameters. You can also add the set of a
    file (**Add from File…**), one file or several at once. The set's
    parameters are added to the parameters there. A parameter of the same
    name takes the set's value, and the other parameters stay. If the set
    was saved with a script, the set puts the script in the Script field.
    If the set was saved without a script, the field stays as it is. One
    **Undo** takes back the whole set, script and parameters.
  - To carry a script and its parameters without keeping a set, use
    **Copy Set**. It puts the script and the parameters on the clipboard,
    as the text of a set file. Then use **Paste Set** on another line or
    link. The other line can be in this conversation or another, and in
    this module or another. Paste Set adds the script and parameters as
    **Add Set** adds a saved set, again with one Undo. You can also paste
    what you copied into a message to another builder, and paste it back
    from such a message. If the text on the clipboard is not a set, the
    log says so, and nothing changes.
  - **Manage Sets…** and **Open Sets Folder** are in the menu of Add Set.
    They work as those of the [Variables window](05-blueprints.md) do. In
    the Parameter Sets window, you rename or delete a saved set. **Undo
    Delete** puts the last deleted set back.
  - Saved sets are small JSON files, `NAME.params.json`, in the
    `parameter-sets` folder of Moonglow's data folder (see [where
    Moonglow keeps its
    files](13-troubleshooting.md#where-moonglow-keeps-its-files)). You
    can copy them in, share them, or write them by hand:
    `{ "script": "ttc_c_skillcheck", "parameters": [ { "name": "CHECK", "value": "12" }, { "name": "DC", "value": "1" } ] }`.
    You can leave out `script`. Values are text, as the game's parameters
    are. Moonglow reads a number written without quotes as its text. If a
    file there is not a set, the list shows it as "NAME (not a set)".
    With the pointer resting on it, the list shows what is wrong with the
    file.
- **Other Actions**: This section has the animation that the speaker
  plays (**Play animation**), and the sound that the speaker says (**Play
  sound**, with **Play** to hear it). It also has the journal entry that
  the line sets (**Journal**: a quest and an entry).
- **Comments**: This section holds notes for the builder. On a link, it
  holds the link's own notes.

The **Conversation** panel is under the Node section. It holds the
conversation's own settings, which Aurora calls Current File. These are
the scripts that run when the conversation ends normally or is aborted,
and whether the camera may zoom in.

**Tokens** (`<FirstName>`, `<Class>`, custom tokens…) go into the text
from **Token…**. The game replaces them when the line is spoken. A
language can have tokens of its own. The game's Polish has many tokens
that English does not have. Token… lists the tokens of the language that
you edit (Options › Language). In the **…** window for a text in several
languages, the row of each language has its own **Token…**. Its list
resizes with its window. A token goes in where the caret was last in the
text, in place of the selected text. If the caret was never in the text,
the token goes in at the end.

## Saving a conversation under another name

**Save As…** makes a copy of the conversation that is open, under a name
that you give. Use it to make a changed copy of a conversation, for
example for a copy of a creature. The name field starts with the name of
the conversation, selected, so that you can type the new name over it.
A name has at most 16 characters. Moonglow makes letters lower case and
leaves out spaces, as for every resource name.

- The copy has the conversation as you see it, with your changes.
- The editor then shows the copy.
- The original conversation loses the changes that you made since you
  opened it, as with **Cancel**. If you saved the module while the
  conversation was open, the original stays as you saved it.
- If the module has a conversation of the new name, the window says so,
  and **Save** replaces it.

It is one step, and you can undo it. Undo takes the editor back to the
original, and Redo takes it to the copy again. To copy a conversation that is not
open, use **Edit Copy…** in the [module tree](02-main-window.md#the-module-tree).
Then set the copy as the creature's conversation on its Properties
page.

## Writing conversations elsewhere

**Export** writes the conversation in other formats:
- **Plain text**: a script that you can read, for proofreading or review.
- **CSV**: one row per line. `E3` is an NPC line, and `R5` is a reply.
  Each row has the line's speaker, text, condition, action, and comment.
  The condition and the action each have their script parameters,
  written as in Twine and Ink below: `c_has item=gold`. The file also has
  a column for each other language that the lines have text in:
  `text_fr`, `text_de`, `text_it`, `text_es`, `text_pl`. A feminine text
  has a column of its own, for example `text_fr_f`. English's feminine
  text is in `text_en_f`. If you chose another language in Options ›
  Language, its column is there even while no line has text in it, ready
  for translation. Moonglow also reads a column that you add by its name.
  Edit the text in a spreadsheet, or have it translated. Then **Import
  Lines…** reads back the speakers, texts, and comments of the lines that
  the file names, as one step that you can undo. If you leave a
  language's cell empty, Import Lines… takes that language's text off the
  line. Lines whose text comes from the game's talk table show as empty.
- **Twine** (Twee 3, for Twine 2 or Tweego) and **Ink** (for Inky): the
  conversation as a branching story.

To export several conversations at once, choose them in the module tree
(Ctrl or Shift and a click), and right-click one of them. **Export ›
Export as Ink** (or **Twine**, **Text**, **CSV**) writes each
conversation into a folder that you choose. Each file has the name of its
conversation (`gate.ink`). The command writes each conversation as this
Export writes it. It writes a conversation that is open here as the
conversation is in the editor (see [the module
tree](02-main-window.md#the-module-tree)). `mg dialog-export MODULE A.dlg B.dlg --to FOLDER --format ink`
(or `--all`) does the same from the [command line](11-command-line.md).

**File › Import Conversation** reads a Twine (`.twee`) or Ink (`.ink`)
story as a new conversation, with the name of the file. Thus you can
write dialogue in those tools and bring it in. This is the mapping:
- **NPC lines** are passages (Twine) or knots (Ink). Tags give a line's
  speaker, action, journal update, and sound: `speaker:TAG`,
  `do:a_script`, `journal:q_rats:20`, `sound:vs_hello`. In Ink, a tag
  goes on its own line, as `# do:a_script`.
- **Other Actions and the comment** are also tags, of an NPC line or of a
  reply, where a line has them: `anim:talk-forceful`, `delay:500`, and
  `comment:Asked about the sword`. In `anim:talk-forceful`, the animation
  is named as Other Actions names it, in lower case with `-` for its
  spaces, or by its number. Moonglow escapes the characters of a comment
  that Ink or Twine reads as syntax, as it escapes the characters of a
  parameter (below). The tags of a Twine passage cannot hold a space.
  Thus there Moonglow also escapes the spaces of a comment
  (`comment:Asked%20about%20the%20sword`). In a Twine reply, these tags go
  in braces, as the action does:
  `[[Bye. {anim bow} {comment Leaves for good}->END]]`. An animation that
  plays once has `loop:0` beside it. Such a line has its `AnimLoop` at 0.
  Neither Moonglow's Other Actions nor Aurora's shows `AnimLoop`.
- **The conversation's own settings** (Current File) are the scripts that
  run when the conversation ends and when it is aborted. Where they are
  not Aurora's own, the settings also include the delays before NPC lines
  and before replies, and the camera kept from zooming in.
  - Ink: tags before the first knot: `# end:gate_done` and
    `# abort:gate_done`, `# delay-entry:500`, `# delay-reply:500`,
    `# zoom:no`. If nothing follows the colon, no script runs.
  - Twine: an object of Moonglow's in the story's data,
    `"moonglow": {"end":"gate_done","abort":"gate_done"}` (and
    `"delay-entry"`, `"delay-reply"`, `"zoom"`). Twine drops this object
    when it exports the story. Moonglow also writes a copy in the story
    stylesheet. Keep the `/* Moonglow settings ... */` comment there.
    If you edit the Twee file by hand, Moonglow reads the object in
    `StoryData` first and uses the comment only if the object is missing.
  - A story that gives none of them makes a conversation with Aurora's
    settings (`nw_walk_wp` for both scripts). An example is a story that
    you wrote in Twine or Inky. If `mg dialog-import --force` puts the
    story in the place of a conversation, the settings of that
    conversation stay as they are.
- **Player replies** are the links of a passage, or the choices of a
  knot. They lead to the next NPC line or to `END`.
  - Twine: `[[Who are you? {if c_curious} {do a_note}->E5]]`.
  - Ink: `+ {c_curious} [Who are you?] # do:a_note -> E5`. The condition
    is declared with `VAR c_curious = true`. The tags go before the
    divert, as Inky wants them. Moonglow also reads the other order.
  - An empty reply is `(Continue)`.
- **Several NPC lines to choose from**: the game says the first line
  whose condition passes.
  - Twine: a passage with the tag `npc-choice`, and its links
    `[[if c_seen->E2]]` and `[[otherwise->E3]]`.
  - Ink: a knot of conditional diverts, `{c_seen: -> E2}` then `-> E3`.
- **A passage or knot reached twice** becomes a link.
- **Script parameters** (a script reads them with `GetScriptParam`)
  follow the script's name as `name=value`, separated by spaces. If a
  name or a value has a space, or is empty, it goes in quotes:
  `do:a_give item="gold coins" count=5`, `{if c_has item=gold}`.
  - Ink: the parameters of a condition are a tag that names the
    condition: `+ {c_has} [Here it is.] # if:c_has item=gold -> E4`.
    Before a conditional divert, the tag is on its own line just above
    the divert: `# if:c_seen times=2` then `{c_seen: -> E2}`.
  - Twine: the parameters go in a reply's braces and in an `npc-choice`
    link, as above (`[[if c_seen times=2->E2]]`). The tags of a passage
    cannot hold a space. Thus there the action of an NPC line takes its
    parameters as a web address does:
    `do:a_give?item=gold%20coins&count=5`.
  - In a name or a value, Moonglow writes these characters as `%` and
    their hexadecimal code: `%`, `"`, `\`, line breaks, and the
    characters that Ink or Twine reads as syntax (`# / { } [ ] | < >`).
    For example, `"` is `%22`, and `#` is `%23`. Thus the story stays
    valid Ink and Twine.

Moonglow escapes the text that it writes where the format would read the
text as syntax. In Twine, it writes HTML character references, which story
formats show as the characters. In Ink, it writes backslashes, and it
writes a blank line as `//`. Only the English text goes out to Twine and
Ink, because a passage holds one text. The CSV carries the other
languages. Every conversation that the game and its modules ship plays
the same after a round trip through Twine or Ink. Moonglow refuses Ink
beyond this subset (stitches, gathers, logic), and gives the line number.

## The Script Wizard

From Text Appears When… or Actions Taken, **Script Wizard…** writes a
script without typing. Check the conditions to test, or the things to do:

- The conditions are items the player carries, skill checks, local
  variables, class and level, race, gender, alignment, abilities, feats,
  skills, and a random chance.
- The things to do are to give or take items, gold, and experience, to
  set local variables, to change a faction, to open a store, and others.

Fill in a page for each, and name the script. **Finish** writes the
source, compiles it, and sets it on the line, as one step that you can
undo. The script belongs to the module, like any other script. To change
it later, open it in the script editor.

At its left, the wizard shows a **step list** ("Step N of M"). The steps
are Choose, one step for each condition or action page, and Name. Steps
that are done have a check. The current step is highlighted, and the
steps to come are dimmer. A page that you did not check on the first page
shows as off. Thus the list never changes length. If you make the window
too narrow for the list and the page, the window leaves out the list.
Over each page, a **page bar** (an icon and the page's question) stands
where a heading was. The footer holds **< Back**, **Next >** (the main
button), **Finish**, and **Cancel**. On the last page, **Finish** is the
main button and **Next >** is off. **Finish** is off while the name is
not a ResRef. **Enter** presses the main button whenever that button is
enabled, also while a text field has the keys. **Escape** is Cancel. You
can resize the window. It opens at 720 by 500, and it is never smaller
than 560 by 420. On the last page, **Start the script editor** is in the
window's body.

The conversation stays live behind the wizard. Lines can be deleted or
put back in the conversation meanwhile. If so, Finish sets the script on
the line that the wizard was opened for, wherever that line is now. If
that line is gone, Finish writes nothing, and the log says so. The wizard
then stays open with what you chose. Undo the change and finish again, or
cancel.

An amount of gold or experience is a whole number from 1 to
2,147,483,647. This is the most that a script's integer holds. If you
type anything else there, the script gives or takes nothing. A float
variable's value is a number. The wizard does not take `nan`, `inf`, or
numbers past what a float holds.

## Backups

While a conversation with unsaved changes is open, Moonglow backs it up
as `<name>.bak` every 5 minutes, as Aurora does (Options › Conversation
Editor). The backups go in a `conversation-backups/<module>` folder in
Moonglow's data folder (see
[Troubleshooting](13-troubleshooting.md#where-moonglow-keeps-its-files)).
If there is no data folder, Moonglow writes no backups. Moonglow's
recovery copies (see [Modules](03-modules.md)) also keep the whole module
safe.
