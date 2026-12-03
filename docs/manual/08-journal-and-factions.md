---
type: Manual Page
title: Journal and factions
description: The Journal Editor and the Faction Editor.
tags: [manual, journal, factions]
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-03T08:23:02Z }
---

# Journal and factions

## The Journal Editor

To open the module's journal, choose **Tools › Journal Editor**
(Ctrl+Alt+J). Or double-click `module.jrl` under **Journal and Factions**
in the module tree. The journal opens in a tab of its own. It shows the
quests (categories) that players see in their journal, and the entries of
each quest.

The header of the editor holds these controls:

- **Add**, with its word.
- **Copy**, **Cut**, **Paste**, **Delete**, **Expand All**, and
  **Collapse All**, as icons. The tooltip of each icon names it.
- **OK** and **Cancel**, at the end of the header. **OK** keeps what you
  did and closes the editor. **Cancel** sets back everything that you did
  since you opened the editor, and closes it. This includes the changes
  in the panels of the Right Dock.

**Add** works as follows:

- If a quest is chosen, Add adds an entry to that quest.
- If an entry is chosen, Add adds an entry to the quest of that entry.
- An entry that Add adds goes at the end.
- If nothing is chosen, or Root is chosen, Add adds a quest.
- Add chooses the new quest or entry.

**Delete** chooses the node that took the place of the deleted node.
If the deleted node was the last, Delete chooses the new last node. After
you delete an entry, this is an entry of the same quest. If the quest has
no entries left, it is the quest itself. After you delete a quest, it is
a quest.

**Paste** puts a copied quest at the end. It puts a copied entry into the
chosen quest.

The tree lists the quests under **Root**. Each quest shows its tag in
brackets and its count of entries. At first the quests are closed, as in
Aurora. To open a quest out to its entries, click the arrow before it, or
double-click it. **Expand All** and **Collapse All** open or close all the
quests. Each entry shows its ID (`[0030]`) and the start of its text. An
entry that ends its quest has an **End** badge. If the name of a quest or
the text of an entry is a talk-table string, the tree shows that string.
The quest names and entry texts of the original campaign are like this.

To edit a node in the Right Dock, choose it:

- **Entry**: This panel is for a chosen entry. Its title gives the entry's
  ID and the tag of its quest, for example "[0030] of M1Q5_Bertrand". The
  panel shows:
  - the ID. Scripts set this ID.
  - **Finish category**: the entry ends the quest.
  - the Text, in the language that you edit, under a heading that names
    that language. If the text comes from the talk table, the heading also
    gives the string's number. The **…** button gives the other languages.
- **Category**: This panel is for a chosen quest, or for the quest of the
  chosen entry. Its title gives the quest's tag. The panel shows:
  - the Name;
  - the Tag. Scripts and conversations refer to the quest by its tag.
  - the Priority;
  - the XP, which is the experience that the quest gives;
  - the Comments.

If a panel has nothing to show, it tells you what to choose. If the
window is less than 1400 points wide, the two panels are tabs of one bar.
If the journal is in a window of its own, its Entry and Category panels
are in the right pane of that window.

A number (ID, XP) is set while you type it. A text is set when you leave
its field. Enter also sets the Name and the Tag. In Text and Comments,
Enter starts a new line. To set them, leave the field, or choose a
different node.

What you type stays with its quest or entry. If the journal changes while
you type, Moonglow sets the text on the quest or entry that you typed
into. Such changes are an entry that is added, cut, or
deleted, an Undo, or a save of the module.

Something else can write the whole journal while you type: a plugin, a
module-wide Find and Replace, or a rename of something that the journal
refers to. Then Moonglow finds the quest again by its tag, and the entry
by its ID. Sometimes this does not identify one quest or entry (two entries
with one ID, as a pasted copy has). Then Moonglow
drops what you typed. It does not set it on a different quest or entry.

While a text waits to be set, **Redo** is not available. This applies to
the Top Bar, the Edit menu, and the key. Leave the field first.

Each change is one step of **Edit › Undo**. The Status Bar counts the
quests and the entries. It also tells you what a click and a double-click
do over the tree.

Conversations set journal entries from the **Journal** row of a line's
**Other Actions**. This row is on the Data tab of the Node section (see
[a line's Data](06-conversations.md#a-lines-data)). Scripts set journal
entries with `AddJournalQuestEntry`.

## The Faction Editor

To open the module's factions, choose **Tools › Faction Editor**
(Ctrl+Alt+F). Or double-click `repute.fac` under **Journal and Factions**
in the module tree. The factions open in a tab of their own. They are the
five standard factions (PC, Hostile, Commoner, Merchant, and Defender) and
the module's own factions.

The header holds these controls:

- the switch **Basic | Advanced**;
- **Add Faction…**;
- **Remove Faction** and **Change Name…**. These two are off for a
  standard faction.
- **OK** and **Cancel**, at the end of the header. **Cancel** sets back
  everything that you did since you opened the editor. This includes the
  renumbering of the module's objects that a removal causes.

**Advanced** shows the matrix. The matrix shows how each faction (a row)
regards every other faction (a column). The values go from 0 (hostile) to
100 (friendly). The values 11 to 89 are neutral. A hostile cell has a red
frame, and a friendly cell has a blue frame. The row and column headings
stay in place when the matrix scrolls.

To choose a cell, click it. Then:

- the arrow keys move the choice;
- a number that you type, then Enter, sets the value;
- Escape stops the typing, and sets nothing;
- Tab sets what you typed, as Enter does.

The matrix keeps the keys: Tab does not leave it. To go on to the next
pane, press **F6**. To change a cell, drag it sideways. To type a value,
double-click the cell.

**Basic** shows a chart of how the chosen faction regards each of the
other factions. Each has a slider. **Full detail**, at the foot of the
chart, also shows how each of the other factions regards the chosen
faction. In Basic, you choose the faction in the Outliner. If the Left
Dock is folded to its strip, the Outliner button on the strip opens the
Outliner. A click on a name in the chart chooses the other faction. The
Reaction panel tells you about that other faction.

The Right Dock follows the choice:

- **Faction**: This panel shows the chosen faction's Name and Parent.
  They are read-only here: Change Name… renames a faction of the module's
  own. The panel also shows **Global effect**. Global effect makes a
  faction act as one: when a player angers one member, all the other
  members turn too. Global effect is off for a standard faction, because
  the game has the setting for it.
- **Reaction**: This panel shows the chosen cell in words ("Guards is
  hostile toward Commoner."), a slider, and the value. It also shows the
  scale: Hostile 0 to 10, Neutral 11 to 89, Friendly 90 to 100.
- **Reactions**: This panel is in Advanced only. In Basic, the chart shows
  the same. The panel shows how the chosen faction regards each of the
  other factions. A click on a row chooses its cell. With **Full detail**,
  the panel also shows how each of the other factions regards the chosen
  faction.

If the window is less than 1400 points wide, the panels are tabs of one
bar. If the Faction Editor is in a window of its own, its factions are in
an Outliner at the left of the window. Its panels are in the right pane of
the window.

The Outliner lists the factions:

- A click chooses a faction.
- The arrow keys move the choice.
- A letter goes to a faction by its name.

You can choose PC in the Outliner in Advanced too. PC has no row in the
matrix, because the feelings of PC itself are not stored. Thus
the matrix rings no row. The Reaction panel tells you this. With Full
detail, Reactions shows how the other factions regard PCs.

Each change is one step of **Edit › Undo**: a value that you type, a drag
that you let go, or a slider that you let go. The Status Bar tells you
what the pointer can do where it is:

- over a cell: Click, Drag, and Double Click;
- over a name in the chart of Basic: Click;
- over the slider of that name: Drag.

At its right end, the Status Bar counts the factions and the factions that
the module added ("49 factions", "44 added by the module").

**Add Faction…** opens the Add Faction window. In it you set a Name,
**Global effect**, and the Parent. The new faction starts with the
attitudes of its Parent.

**Change Name…** (the Change Faction Name window) and **Remove Faction**
change the module's own factions. You cannot rename or remove the five
standard factions. If an object of the module still belongs to a faction,
Moonglow does not remove that faction. The log then tells you which
objects belong to it. If the faction is removed while its Change Faction
Name window is open, the window closes.

Moonglow does not edit a `repute.fac` that it cannot read. It also does
not edit a `repute.fac` that has fewer than the five standard factions.
In such a case, the editor tells you so in place of the matrix, and the
file stays as it is.

Creatures, doors, placeables, triggers, and encounters belong to a
faction. You set it on their Advanced page. For a creature, it is in the
Palette section of its Basic page, with **Edit Factions** beside it.
**Edit Factions** opens this editor.

These pages do not offer the PC faction, because it belongs to the
players alone:

- When the game loads a creature of the PC faction, the game puts it in
  Hostile. There, it fights the players.
- A placeable, door, or trigger keeps the PC faction. Others regard it as
  they regard players. It regards a player as hostile. A player regards
  it as neutral.
- An encounter of the PC faction spawns nothing when a player enters it.

If an object's file has the PC faction, the object keeps it until you pick
a different faction. The page shows it as "PC (not for objects)". Verify
Module warns about it, except on a trigger. Aurora writes faction 0 for a
trigger whose blueprint has no faction. Thus ordinary triggers have it.
