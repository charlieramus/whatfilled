charlie

# WhatFilled — v0.4.0 1/3: From the Answer to the File
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` first, then `PLAN.md`. `v0.3.0` is published. **The answer is a dead end:** the rows under "Arrived" and "May have grown" are plain text (`fill` in `ui/page/page.js`), so whoever wants to see `C:\Users\me\Videos\holiday` has to find it on the map by eye. And the window names folders only. The largest single files that arrived are worked out every time (`Arrived::files` in `crates/arrivals`, largest first), but `ui/bridge/src/answer.rs` never sends them. This log is 1 of the v0.4.0 set (V7 from the answer to the file → V8 what kind of files → V9 how full the drive is, and the release).

**A row = one line of an answer. A click on it shows the same thing on the map, with its details and "Show in Explorer".**

This log builds only rows that can be clicked, and a list of the biggest new files. It does **not** build kinds of files (V8), free space or a release (V9), or a search. It opens no file, and changes none.

## Decisions
Proposed by Claude. Charlie chose the features and their order on 2026-12-20, and has not reviewed the details yet.

- **A row does what the map does.** A click on a folder goes into it, and a click on a file chooses it in its folder. "elsewhere in" a folder goes into that folder. Nothing new to learn.
- **The details are the one place for actions.** "Show in Explorer" stays there, and the rows get no buttons of their own.
- **There is a way back.** The lists are below the map, so a click scrolls up. The details then offer "Back to the list", which returns to the same row.
- **A file can be too small for a block of its own.** The map then marks the block it is in, "many small files", and the details are still about the file itself.
- **Biggest files are a second view of "Arrived", not a third answer.** Two buttons above that list, "Folders" and "Files", and folders come first. Both views are about the same total, so they must never stand side by side as if they could be added up. **This is the decision to look at first.**
- **What has no place to go stays text:** "files that NTFS keeps for itself" and the line for all the rest, unless the map can really show it.
- **The command and "Copy as text" do not change.** The longest report has 28 lines and must fit on 30.
- Thin feature: three stages.

---

## Before Stage 1 (Charlie, once)
- Look at the decision about "Folders" and "Files" above.
- **Ask one person to try `v0.3.0` on their own drive,** over a call with a shared screen if that is easier. This does not hold up the stages, but the earlier it happens, the more it can change. What stops them goes into `NOW.md`, and before everything else in this set.
- The branch is `updatelog/v7`, from `main`. V7, V8 and V9 each get a branch, and each is merged before the next one starts. A merge also updates the public demo.

No stage of this log needs an admin prompt. All three features are tried on Charlie's real drive in V9.

---

# Stage 1 — Rows That Can Be Clicked

```
Let a click on a row of either list show that file or folder on the map.

1. ui/bridge/src/answer.rs: a place that arrived gets its `item`, as a file that may have grown has
   already. `Place::at` in crates/arrivals knows it. NTFS's own files and unknown locations have the
   groups that the map uses.
2. The map needs the folders from the drive down to the item, with their items and not only their
   names. Find the smallest way to give them: a new question, or more in the answer to `details`. The
   first name of a file decides, as everywhere else.
3. ui/page: a click on a folder makes it fill the map. A click on a file makes its folder fill the map
   and chooses the file. `enter` and `choose` do most of this. The trail above the map must be right,
   and every step of it must work.
4. `tell` is about a block now, and a small file has none. Make the details work for such a file too,
   with its path, size, dates, whether it arrived in the period, and "Show in Explorer".
5. Scroll to the map, put the focus there, and offer "Back to the list" in the details. It returns to
   the same row. It goes away when the map shows something else or the lists are new.
6. The path in a row becomes a button that looks like a link, as docs/design.md says for things inside
   of text. Long paths must still go on in the next line.
7. The period does not change with any of this.
8. Look at it in light, dark, a contrast theme and at 360 pixels, with the keyboard only, and in the
   demo inside another page: scrolling must not take the page around it along in a way that confuses.

Verify: the full check set for both workspaces (format, clippy, cargo test, the wasm32 build, cargo
deny check), the demo build, and node --test for ui/demo/tests/demo.test.mjs and
ui/page-tests/*.test.mjs. New tests: every kind of place, a file with several names, a file without a
block, a file at the top of the drive, an unknown location, and a question about an item that does not
exist. Add a click and the way back to the browser test, which runs on CI. The shared file
crates/cli/tests/report.txt must still fit all three sides.
```

## Stage 1 Report

_Pending._

---

# Stage 2 — The Biggest New Files

```
Show the largest files that arrived, as a second view of the "Arrived" list.

1. ui/bridge/src/answer.rs: the answer to `lists` gets the largest files that arrived, at most as many
   as the other lists have, each with item, path, label, size and the date it arrived, and the number
   and size of the rest. crates/arrivals has them sorted already. Nothing new is worked out there.
2. ui/page: "Folders" and "Files" above the arrived list, built like the buttons for 24 hours, 7 days
   and 30 days. The total above them stays the same for both. Rows work as in Stage 1.
3. The choice stays when the period changes. It is gone when the window closes: nothing is saved.
4. "May have grown" is about files anyway and gets no buttons.
5. Nothing arrived, only one file, and only empty files must all read right.
6. A screen reader hears which view is chosen, and the new list is not read out in full.
7. Measure the `lists` question before and after, with crates/view/examples/speed.rs or beside it.
   `NOW.md` and the Stage 3 Report of V6 have the old numbers for a real drive.

Verify: the full check set as in Stage 1. New tests: the order, the limit and the rest, a file with
several names counted once, a label, and that files and folders have the same total. Report the time
of the question, and how large the answer is now.
```

## Stage 2 Report

_Pending._

---

# Stage 3 — Coherence + Verify

```
Check that rows, map, details and documents agree, and write it down.

1. Run the full check set for both workspaces, and wait for CI and fuzzing.
2. Walk through the demo twice, with the mouse and with the keyboard only: from the large answer to
   one file in Explorer's place, and back. Count the steps, and write down every moment where it was
   not clear what to do next.
3. Try to break it: click a row while the map is still changing, while the slider moves, after the
   window got narrower, and twice in a row.
4. docs/design.md: rows, the two views and the way back, in a few rules.
5. LIMITS.md only if something new can be wrong. README.md waits for V9.
6. NOW.md: V7 is done, and what is open.

Verify: the full check set; CI green. Report anything that was skipped and why.
```

## Stage 3 Report

_Pending._

---

# After These Stages
- From "48.6 GB arrived" to the file itself in Explorer is two clicks, without searching the map.
- V8 says what kind of files it was, and uses the same details and rows.
- Still not planned: a search, opening files, and anything that changes them.
