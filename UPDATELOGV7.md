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

**Done. A click on a row of either list shows that file or folder on the map, with its details, and "Back to the list" returns to the same row.**

**How it works**
- **Every path is a button that looks like a link.** A folder fills the map, "elsewhere in" a folder goes into that folder, and a file is chosen in its folder. NTFS's own files and files in an unknown location can be clicked too, because the map has a group for each. Only the line for all the rest stays text.
- **The page then scrolls to the map,** but only if a part of the map or the details can't be seen, and the map gets the focus.
- **The way back** puts the row where it was on the screen, with the focus on it. It stays while other blocks of the same map are chosen, and goes away with another folder or with new lists.
- **The period** stays as it is.

**The smallest way to get the folders (item 2)** was more in the answer to `details`: `folders` has everything from the drive down, with item and name. No new question was needed. Going into a folder on the map uses the same answer now, so the trail is made in one place. The rule for which folder something is in was inside the tree of the map. It is one function now, and both use it.

**Files without a block (item 4).** The map marks the block with the many small files, and the details are about the file and say so. An empty file can have no block at all, and then nothing is marked. Whether such a file arrived or may have grown can't be read off a block, so the question `light` can name one file, and the same rules as everywhere decide. This matters on a large drive: there, a file of more than 100 MB can be too small for a block.

**Also changed**
- The answer to `lists` has the `item` of each place, and so does the shared file `report.txt`. The text of the command and of "Copy as text" is the same.
- **The second half of a double click does nothing** on the buttons that the page makes, because something else can be under the mouse by then.
- If two maps are asked for quickly, only the newest is drawn.
- After the window got narrower, a chosen file is chosen again even if it lost its block.

**Looked at** in Chrome without a window, with real mouse and key events: light, dark, a contrast theme, 360 pixels, and with Tab, Enter and Space. The made-up disk has no tiny files in its lists, so the test put three rows there: a tiny file, NTFS's own files and a file at the top of the drive. All 69 checks pass. **In the demo inside another page,** only the frame scrolls, and the page around it stays where it is. So if the frame is higher than the screen, the top of the map can be out of sight after a click.

**Verify:** format, clippy and `cargo deny check` pass for both workspaces, and the WebAssembly build and the demo build too. All tests pass: 158 and 17 with Rust, and 24 with `node --test`. New with Rust are 3: the folders lead to every file and folder of a made-up drive, every kind of place, and a file without a block. They cover a file with several names, a file at the top, an unknown location and items that don't exist. **The browser test ran here for the first time,** in Chrome with Google's chromedriver: 8 pass, with the click, the way back and the frame. Firefox runs on CI only.

**`/verify` is red here, and not because of this stage:** it sets `CI`, and with that one test of the helper wants admin rights. Without `CI` the test passes, but says that it tested nothing, as before. On CI it has those rights. A real screen reader was not tried.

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

**Done. Above the "Arrived" list are two buttons, "Folders" and "Files". "Files" shows the 100 largest files that arrived, and the total above them stays the same.**

**How it works**
- **The answer to `lists`** has `files`: up to 100, largest first, each with item, path, label, size and the date it arrived. `other_files` has the number and size of the rest. Nothing new is worked out in `crates/arrivals`.
- **A row works as in Stage 1:** it leads to the file on the map, and back.
- **The choice stays** when the period changes. It is only in memory, so it is gone when the window closes.
- **"Back to the list" goes away** when the other view is chosen, because the row is gone then.
- "May have grown" has no buttons, and the command and "Copy as text" write the same as before.

**It already shows something that the folders don't:** on the made-up disk, the game is the largest folder, but the largest single files are two videos from the phone.

**Nothing, one and empty files:** "nothing" with an empty list, "2 KB in 1 file" with one row, and "0 bytes in 2 files" with two rows of "0 bytes". The buttons stay in all of these, so that nothing jumps.

**A screen reader** gets the chosen view from the button, which says that it is pressed and keeps the focus. The list is not announced. This was checked in the page, and not with a real screen reader.

**Measured** with `ui/bridge/examples/speed.rs`, which is new. It asks the whole question, as JSON, on the same made-up drive as `crates/view/examples/speed.rs`, with 2 million files and folders. Median of 9, and the higher one of two runs:

| Period | Before | Now | Answer before | Answer now |
|---|---|---|---|---|
| 1 day | 95 ms | 73 ms | 7 KB | 36 KB |
| 7 days | 169 ms | 146 ms | 5 KB | 33 KB |
| 30 days | 294 ms | 282 ms | 5 KB | 34 KB |
| 90 days | 523 ms | 501 ms | 5 KB | 32 KB |
| all 1000 days | 2,125 ms | 2,087 ms | 12 KB | 35 KB |

The differences in time are how much this computer varies, and not a gain. The answer is larger by about 30 KB, because it has up to 100 more paths. Its numbers can't be compared with those of C: in V6 (54 to 515 ms), where fewer files arrive in a day. V9 measures C: again.

**Verify:** format, clippy and `cargo deny check` pass for both workspaces, and the WebAssembly build and the demo build too. All tests pass: 158 and 18 with Rust, 24 with `node --test`, and the browser test in Chrome with a new step for the two views. Firefox runs on CI only. The new test with Rust has the order, the limit, the rest, nothing, only one file, and the same total for both views. The label and the file with two names are in tests that were there before. **Looked at** in light, dark, a contrast theme and 360 pixels, with the mouse and the keyboard: 54 new checks, and the 69 of Stage 1 again. `/verify` has the same red as in Stage 1, the helper's test that wants admin rights.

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

**Done. Rows, map and details agree, also when answers come late and in another order. One old bug was found and fixed. The documents have the new rules.**

**2. From the large answer to one file, and back,** in the demo. The button "Show in Explorer" was put in for this, because the demo has none.

| | Steps |
|---|---|
| Mouse, a file in "Folders" or "May have grown" | 2 clicks: the row, "Show in Explorer" |
| Mouse, the largest new file | 3 clicks: "Files", the row, "Show in Explorer" |
| And back to the row | 1 more |
| Keyboard, the largest new file | 12 Tabs to "Files", and 15 keys until the file is shown. 19 with Explorer and the way back |

**Where it was not clear what to do next.** This is what Claude noticed. A second person can tell more.
- **At the top of the page,** nothing says that the lists further down can be clicked. On a screen of 800 pixels, they are out of sight.
- **"Files"** is only found by who scrolls to the list. Its best case is the question "which file was it?", and the page doesn't raise that at the top.
- **With the keyboard,** the two links of the demo, the periods, the map and the slider come first.
- None of it was changed, because it would move things on the page for a guess. It is in `NOW.md`, to be watched with the second person.

**3. Trying to break it:** 54 checks, with answers that are late by up to 120 ms and come in another order.
- **Found:** if the slider moved at the moment when a new map was on its way, the page said "That did not work: This is not the last map." Nothing else was wrong, but the message stayed. Going into a folder on the map could do this before this log too, so v0.3.0 has it. Now the page waits for the new map. No test in the repo has this case, because the browser test can't make an answer late.
- **Held:** four rows at once, a row right after the trail and the other way round, a double click on a row, a row while the slider moves, a row right after the window got narrower, and while it does, wider again, and the other view while a row is on its way. The last click wins, and the trail, the details and the period fit together.
- A double click never reaches "Show in Explorer", even if that button is under the mouse by then.
- If "Back to the list" has the focus when it goes away, the map gets it.

**4. and 5. Documents.** `docs/design.md` has five new rules. `LIMITS.md` says that a file with several names is in the lists and on the map only under the first. That is not new, but a click makes it visible now. `README.md` waits for V9.

**6. `NOW.md`** has V7 as done, and what is open.

**1. Verify:** format, clippy and `cargo deny check` pass for both workspaces, and the WebAssembly build and the demo build too. All tests pass: 158 and 18 with Rust, 24 with `node --test`, and the browser test in Chrome. The looks of Stages 1 and 2 were run again and pass. CI and fuzzing are green for Stage 1 (`d62cbef`) and Stage 2 (`c508bf1`), with the browser test in Firefox and Chrome. The result for this commit can't be in it.

**Skipped:** the window itself was not started. It shows the same page, but "Show in Explorer" from a row was only tried with a stand-in. A real drive waits for V9, as planned. A real screen reader, a phone and Safari were not tried. `/verify` is red for the reason in the Stage 1 Report.

---

# After These Stages
- From "48.6 GB arrived" to the file itself in Explorer is two clicks, without searching the map.
- V8 says what kind of files it was, and uses the same details and rows.
- Still not planned: a search, opening files, and anything that changes them.
