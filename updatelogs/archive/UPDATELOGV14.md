charlie

# WhatFilled — v0.6.0 3/4: Map Tabs and Age
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` ("New for v0.6.0", "Direction") and `docs/design.md`. V12 and V13 are done: gone files have names, borders shrink, chains are one box, pink means gone. Don't redo them. The page (`ui/page/page.js`) has one map, and a `mode` that is `arrived` or, after "Read again", `changed`. This is log 3 of the v0.6.0 set (V12 → V13 → V14 → V15 Downloaded and the release).

**A map tab = another way to colour the same blocks. The blocks, their sizes and the place on the map stay the same.**

This log builds the tabs and the Age map. It does **not** build Downloaded (V15) or release anything.

## Decisions
- **Tabs above the map** (Charlie, 2026-12-21): "Arrived", then "Changes" only after "Read again", then "Age". V15 adds "Downloaded". The switch that the comparison has now becomes one of these tabs, so there is only one switch.
- **Age = how long a file has been here unchanged:** the later of when it arrived and when it was last changed. The changed date alone would call a game installed yesterday three years old. Confirmed by Charlie on 2026-12-21.
- **Never "unused".** Windows' dates for opening files can't be trusted, so the page doesn't use them, and says "not changed for", never "not used for".
- **Colours like a leaf:** fresh green, through yellow, to a dark red-brown for the oldest. Lightness changes in one direction as well, so it reads without seeing red and green apart. Clearly not the orange of "Arrived". Green to red for Age: confirmed by Charlie on 2026-12-21. The exact colours are shown to Charlie in Stage 3.
- **Five steps:** up to 30 days, 6 months, 1 year, 2 years, and older. A folder or a block of small files too small to open shows each step by its share, not an average.
- **No advice.** Old is not "safe to delete".
- **CI:** don't wait for it between stages. Look at it once, on the last commit. No release build.
- Four stages.

---

# Stage 1 — The Tabs

```
1. Put real tabs above the map in ui/page/index.html and page.js, with the roles and arrow keys that
   tabs have. Move the present choice between "What arrived, by date" and the changes into them.
   With one reading there is "Arrived" only, so show no tabs until Stage 3 adds "Age".
2. Give each tab its own key, large line, controls and lists, in one place in the code, so that a new
   tab is an entry and not another set of ifs. Controls that mean nothing in a tab are not shown.
3. Changing the tab keeps the folder, the mark and the scroll position, and asks for no new map.
4. scripts/try-window.ps1 looks for buttons by their names, and only a release runs it. Update it if
   a name changed.

Verify: fmt, clippy and tests for both workspaces, the demo build, node --test, the browser test with
the tabs by mouse and keyboard. Nothing that worked before may be lost: list what each tab shows.
```

## Stage 1 Report

**The tabs** are real ones: a `tablist` with one stop for the Tab key, and the left and right arrow keys, Home and End to go on from there. They stand where the two buttons were, above the large line, because that line and everything below it belong to the chosen tab. That part of the page is the `tabpanel` now. With one reading there is only "Arrived", so there are no tabs. After "Read again" there are "Arrived" and "Changes", and "Changes" is chosen first, as before. The time that was on the old button is in the large line ("Since 16:00: …"). They have a line under them and not the look of a pressed button, because they change more of the page than those do.

**One entry for each tab.** `tabs` in `ui/page/page.js` has for each one: its name, if it is there at all, if it goes by the period, the parts of the page that only some tabs have, the large line and those under it, the words for a screen reader, its question about the blocks, what the map needs from the answer, its key, and its line in the details. The buttons are made from it, and the `mode` with its ifs is gone. V15 needs one more entry, and new parts in `index.html` if it has some.

**What each tab shows,** the same as before this stage:

| | Arrived | Changes |
|---|---|---|
| Large line | "56.2 GB arrived in the last 7 days" | "Since 16:00: 12.7 GB new or grown, 1.8 GB gone" |
| Under it | Files and free space, the biggest day, what may have grown | Free space and how it changed, what shrank |
| Controls | 24 hours, 7 and 30 days, the slider, the kinds, "Folders" and "Files" | None |
| Key | "Arrived" or the one kind, "May have grown" | "New or grown since", "Gone" |
| Lists | Arrived, May have grown | New, Grew, Shrank, Gone |

In both: "Read again", the trail, the map with its mark, the details, "Copy as text", what is not complete, and the count of all files.

**A change of the tab** asks one question about the light of the map and none for a new map. The folder, the mark, the details and the scroll position stay. "Back to the list" goes away, as before, because its list is not on the page any more.

**A small error from V10 is gone with it:** after a change to "Arrived", a screen reader got the large line of the comparison again, because the new one was not there yet. It gets the right one now.

**`scripts/try-window.ps1`** needs no change: it looks for "Read C:", "Back to the start" and the ids `answer` and `arrived`, and none of them changed.

**Tests:** in the browser test, the tabs by mouse, and by keyboard with all four keys. After each step, the scroll position, the trail, the mark, the title in the details and the blocks themselves are the same ones.

**Checked:** fmt, clippy and all tests in both workspaces (196 and 33), the WebAssembly build, the demo build (158,694 bytes as a download), 31 tests with `node --test`, and the browser test in Chrome 159 (12 parts). Looked at in light, dark and forced colours, and at 360 pixels, where nothing is wider than the page. Firefox was not tried here: CI does that.

---

# Stage 2 — Age, Counted

```
1. In crates/arrivals, as pure logic: the age step of each file, from the later of its arrival date
   (the one that "arrived" uses already) and its modified date, at the time of the reading. A date in
   the future or a missing one is "unknown", its own group, never the newest step.
2. In crates/view, the bytes of each step in each block, with Layout::sums_of or something like it.
   For every block, the steps and unknown add up to exactly the block's bytes.
3. A new question "age" in ui/bridge, with the number of the map: the totals of the steps for the
   drive, and the bytes of each step for each block.
4. Tests: both sides of each limit, a copied file with an old modified date, a future date, no date,
   NTFS's own files, and the sum for every block of the made-up disk.

Verify: fmt, clippy and tests for both workspaces, and the WebAssembly build. Report how long the
answer takes for a large made-up list, and its size in bytes.
```

## Stage 2 Report

**The step of a file** is `Age::of` in `crates/arrivals/src/age.rs`. It counts from the later of `arrived_on`, the same date that "arrived" uses, and the modified date, up to when the list was finished. The limits are 30, 183, 365 and 730 days, and the moment of a limit itself still belongs to the younger step. These are days and not calendar months, so the answer doesn't depend on the time zone.

**"Unknown"** is a file whose later date is in the future, by however little, or that has no date in one of the two places (a zero in NTFS). One missing date is enough: it could be the later one, so the other one can't tell the age. It is a group of its own at the end, and never the newest step.

**In each block:** `View::ages` goes through all files once, and `Layout::parts_of` adds up the bytes of the six groups for each block with everything inside it. For every block, they add up to exactly its bytes. NTFS's own files, and files whose folder could not be found, are counted like any others.

**The question** is `{"ask":"age","map":1}`. The answer has `steps`, the files and bytes of all six for the whole drive with the words for the page, also those with nothing in them, and `blocks`, six numbers for each block of the map. An old number of a map is an error, as for the light. The check for that was there twice, and is one function now.

**How long it takes,** for the made-up list with 2 million files and folders and a map of 1200 × 456 with 2,695 blocks: 57 ms (the median of 9, the longest 68), and 125,892 bytes. It is asked once for each map or change to the tab, and never by the slider, so nothing is prepared or kept in memory for it.

**Tests,** 6 new ones. `crates/arrivals`: both sides of each limit, for either date as the later one; a copied file with an old modified date and an unzipped one with only the date of its name; and future and missing dates. `crates/view`: the sum for every block of the drive, of the two groups and of every ninth folder, on a list with all six groups, NTFS's own files and lost ones. `ui/bridge`: the question. `ui/demo`: the sum for every block of the made-up disk. `questions.json` has the question twice, so the WebAssembly is checked with it too.

**Checked:** fmt, clippy and all tests in both workspaces (200 and 35), the WebAssembly build, the demo build (161,117 bytes as a download, 2,423 more), 31 tests with `node --test`, and the browser test in Chrome 159 (12 parts).

---

# Stage 3 — The Age Map

```
1. Add the tab "Age". Blocks are filled by step, stacked by share where there is more than one. The
   key names all five steps and "unknown", each with its total.
2. The large line says one true thing, such as "212 GB has not changed for more than 2 years". The
   slider for the period is not shown here.
3. A click on a step in the key lights only that step on the map, in the same way as a kind does in
   "Arrived". A second click shows all again.
4. The details of a file say when it arrived and was last changed, as now, and which one counts.
5. Colours for light, dark, more contrast and forced colours. Names on the blocks must stay readable
   on every step. Check the five steps with the common kinds of colour blindness.
6. Give the made-up disk files of every step, so that the demo shows all the colours.

Verify: as in Stage 1. Look at it in light, dark, forced colours and at 360 pixels. Show Charlie a
picture of the colours in both themes before going on, and report what Charlie says.
```

## Stage 3 Report

**The tab "Age"** is one more entry in `tabs`, and it is there after one reading already, so the page always has tabs now. A block of one step has its colour. A folder or a block of small files that is too small to open is stacked by share, with the oldest at the bottom and what is unknown on top (`stack` in `map.js`). It has no slider, no lengths of a period, no lists and no "Copy as text", because that text is about what arrived.

**The key** has all five steps and "unknown", each with its total for the drive. The words changed since Stage 2: "30 days to 6 months" and not "up to 6 months", because that would sound as if the newer ones were in it. Each is a button that lights only its step, and a second click shows all again. A step with nothing in it can't be pressed.

**The large line** is about the oldest step that has something in it: "14.2 GB has not changed for more than 2 years", "In 656 files on C:, …". Without files of that age it says "1 year", and so on, and at last "Nothing is known to be unchanged for more than 30 days". Below: "Counted from when a file arrived or last changed, whichever is later. Not from when it was last used."

**The details** have both dates of a file as before, and then which one counts: "Not changed for 6 months to 1 year, since it arrived", or "since its last change". For a folder they have all steps, the oldest first.

**The colours,** with their contrast to the page, and the smallest distance between two steps beside each other (OKLab × 100), as seen normally and with protanopia, deuteranopia and tritanopia (Machado 2009, complete):

| | Newest to oldest | Contrast | Distance |
|---|---|---|---|
| Light | `#ade398` `#d5bf36` `#b5861e` `#8f4b25` `#5b1f1a` | 1.5, 1.9, 3.3, 6.6, 12.7 | 11, 12, 9, 13 |
| Dark | `#afe29a` `#cdb936` `#b78a2c` `#a3572c` `#7e302a` | 12.0, 9.0, 5.7, 3.3, 2.0 | 12, 13, 10, 12 |
| More contrast, light | `#64bd50` `#928a07` `#855e02` `#6b3413` `#430f0d` | 2.3, 3.6, 5.8, 9.9, 16.0 | 12, 13, 10, 12 |
| More contrast, dark | `#c5ffaa` `#e4cc2b` `#d59c28` `#c86830` `#a73e37` | 15.4, 11.0, 7.3, 4.6, 2.9 | 12, 13, 11, 11 |

The lightness goes down at every step, in all four and with each kind of colour blindness. The third step is the nearest to the orange of "Arrived" (11 to 12), and with protanopia or deuteranopia it is nearly the same colour. The two are never on the map together, and the key says which one it is. "Unknown" is grey with lines. In contrast themes, the steps have no colours: lines that get thicker, up to a full block. Names are dark on the three newer steps and light on the two oldest, with at least 5.3 to 1 in light and dark. On a block with several steps they have a grey ground.

**Charlie** saw pictures of the map in light, dark and with one step lit on 2026-12-21, and said: keep the colours. Charlie also confirmed that the tabs stand above the large line.

**A mistake that only a picture showed:** with one step lit, all other blocks were orange instead of grey. The browser test checks that now.

**The mark** around a chosen block has a thin line inside now, in the colour of the page, in all tabs. Without it, it was lost on the darkest step.

**The made-up disk** was set up 900 days ago and not 420, so that Windows' own files are older than 2 years. It has 40 videos from a camera with a clock that is ahead, for "unknown". They take 2.2 GB, so the drive has 97.3 GB free, and not 99.5. The demo's two pictures still show the old number, and are made again in V15.

**Tests:** 1 new one for the disk (at least 2 GB of every step), the age in the details, the keyboard with three tabs, and one new part of the browser test: the key, the large line, what is not there, all steps on the map, one step alone and back, the three kinds of details, and that "Arrived" is the same afterwards.

**Checked:** fmt, clippy and all tests in both workspaces (201 and 35), the WebAssembly build, the demo build (161,283 bytes as a download), 31 tests with `node --test`, and the browser test in Chrome 159 (13 parts). Looked at in light, dark, more contrast, both forced colours and at 360 pixels, where nothing is wider than the page.

---

# Stage 4 — Coherence and Hand-off

```
1. docs/design.md: the tabs, how to add one, and the colours of Age. README.md: a point for Age.
   LIMITS.md: what the dates can't say. Programs can set them, an update can touch a file without
   anyone using it, and "not changed" is not "not needed".
2. Read the page from the top as a new user. It was "almost too crowded with text" in v0.4.0, so the
   tabs must take away more than they add. Cut words that say the same thing twice, and list them.
3. NOW.md: V14 in the table and under "New for v0.6.0, not released yet". Next is V15.
4. Run the full check set for both workspaces.

Verify: all checks green here, and CI and fuzzing green on the last commit. Report anything skipped.
Don't say that v0.6.0 is done.
```

## Stage 4 Report

**Documents.** `docs/design.md` has the tabs, how to add one, the colours of Age as the fourth job of a colour, and the rules for Age. The old text about two pressed buttons is replaced. `README.md` has a point for Age. `LIMITS.md` has two new ones: "not changed" is not "not needed" or "not used", and the age is only as right as the dates, which programs can set and an update can touch. `NOW.md` has V14 in the table and under "New for v0.6.0, not released yet", and V15 is next.

**Words that are gone,** because something else on the page says the same:
- "What changed since 16:00" and "What arrived, by date" on the old buttons: the tabs say "Changes" and "Arrived", and the large line has the time.
- The heading "Changed since 16:00" above the four lists. It is still there for a screen reader, as "Changes".
- "Measured file by file against the first reading": the large line says since when.
- "What is gone takes no space, so the map only marks the folder it was in, with a dashed edge": the key above the map shows the edge. "A click on a row leads to the folder it was in" stays.
- "The same files by kind" under the kinds: they stand inside "Arrived", under its total.

On the demo's page at 1280 pixels, "Changes" has 480 words now, and had about 510 before this log. "Arrived" has 481 with its tabs, and had 484. "Age" has about 250. So the page is not longer than it was, but "Arrived" is hardly shorter: most of its words are the names in its lists and on the map.

**Two corrections to Stage 3.** With more contrast, names on the middle step had only 3 to 1 in light, and are white now (5.8). In dark, the names on the fourth step are dark now (4.6, and 3.8 before). The line under the tabs was broken below those that are not chosen, and goes all the way now.

**Checked, all green here:** fmt, clippy, `cargo deny check` and all tests in both workspaces (201 and 35), the WebAssembly build, the demo build (161,283 bytes as a download), 31 tests with `node --test`, and the browser test in Chrome 159 (13 parts).

**Not done:** Firefox and Linux were not tried here, CI does that. CI and fuzzing run on the push of this commit, so their result can't stand here: it is in the message of the merge. The window itself was not started, and C: was not read with the tabs. `scripts/try-window.ps1` was only read, and needs no change. No real screen reader was tried. The demo's two pictures are still the old ones. v0.6.0 is not done.

---

# After These Stages
- One map, several questions: what arrived, what changed, how old it is.
- **V15 inherits** the tabs, and adds "Downloaded" as one more entry.
- Residue goes here, not into tickets.
- How much of a real drive is in each step, and in "unknown", is not known. Look at it when V15 reads C:.
- The question `age` takes 57 ms for 2 million files, because it goes through all of them. Not a ticket: it is asked once for each map or tab, and never by the slider.
- At 360 pixels, the key of Age takes six lines above the map.
