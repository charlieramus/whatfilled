charlie

# WhatFilled — v0.6.0 1/4: What Is Gone, by Name
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` ("New in v0.5.0", "Direction", "Open"). v0.5.0 is published. After "Read again", what is gone is shown by folder only, because `Before` in `crates/arrivals/src/compare.rs` keeps 24 bytes for each file and no names. This is log 1 of the v0.6.0 set (V12 gone by name → V13 the map's borders and pink → V14 map tabs and Age → V15 Downloaded and the release).

**A gone file = one that was in the first reading and is not in the second, now with its old name and path if it took 1 MB or more on the disk.**

This log builds only that list. It does **not** touch the map (V13) or release anything (V15).

## Decisions
- **1 MB or more on the disk** (Charlie, 2026-12-21), with the same MB that the page shows. Smaller files stay counted by folder, so the total stays exact.
- **The old path, in full.** Also keep the names of the folders that lead to those files, each once. A folder that was deleted together with its files can then still be named. Confirmed by Charlie on 2026-12-21.
- **In memory only,** as decided on 2026-12-20. Dropped when the window closes, another drive is read, or the second reading fails, as `Before` is now.
- **Never a claim about why.** A file that a program saved by replacing it is gone and new. The page says "gone", not "you deleted".
- **CI:** don't wait for it between stages. Look at it once, on the last commit. No release build in this log.
- Medium feature: three stages.

Stage 1 needs Charlie once, for an admin prompt.

---

# Stage 1 — Keep the Names of Large Files

```
1. In crates/arrivals/src/compare.rs, let Before::new also keep the first name of each file that
   takes 1 MB or more on the disk, and the names of the folders above it. Store them compactly, not
   as one String per file. Kept stays 24 bytes. Before::memory counts the names too.
2. Let Gone carry the files that have a name: old path, bytes, and the folder now (or the nearest one
   that is still there), largest first. The total and the folders stay as they are and still count
   every gone file. A damaged list must not loop or panic.
3. Tests in crates/arrivals/tests/compare.rs: just under, exactly and over 1 MB; a folder deleted with
   its files; a file renamed or moved (no change); a record used again by another file; a record that
   could not be read; a name that is not valid Unicode.
4. Measure on C: with Charlie, with crates/helper/examples/probe if it fits: how many files take
   1 MB or more, and the bytes that Before takes with and without names.

Verify: fmt, clippy and tests for both workspaces, and the WebAssembly build of the crates that have
one. Report the count and the memory. If the names add more than 30 MB, stop and ask Charlie.
```

## Stage 1 Report

**Done. A `Before` also keeps the names of the files that take 1 MB or more on the disk, and `Gone` lists those files with their old path. On C:, that is 39,281 files and 2.5 MB. Charlie accepted one admin prompt. The page doesn't show them yet: that is Stage 2.**

**What is kept** (`crates/arrivals/src/compare.rs`)
- **The limit is `NAMED`,** 1,048,576 bytes, which is 1 MB as the page counts. Exactly 1 MB has a name.
- **The first name of each such file, and once each the names of the folders above it.** All names are one piece of text. Each name takes 8 bytes more, for its folder and its end, and each file 16 more, to find it by its record. `Kept` still has 24 bytes. `memory()` counts the names, and `memory_of_names()` says how much they are.
- **A path always ends.** Every name is stored after that of its folder, so there is no way in a circle, whatever was on the disk. Folders inside each other are under `<unknown location>`, as in the parser.

**What is gone** (`Gone::files`): bytes, the folder of today or the nearest one that is still there, and the old path, largest first. The total and `folders` are as they were, and still count every gone file.

**One deviation:** a gone file has no path as text. `Gone::path` puts it together when it is asked for. A damaged drive can give each file a path of 32,767 characters, and all of them at once could take many GB. For that, a comparison shares the names of the first reading and keeps them until it is dropped. So all names of large files stay in memory as long as the comparison is shown, not only those of gone files. They go when the window closes, or another reading starts.

**Tests:** 8 new ones, 23 in `compare.rs`: 1 byte under, exactly and over 1 MB, with the same paths as the parser writes; a file deleted with its folders; a rename and a move (no change), and a folder that was renamed (the old path stays); a record used again; a record that could not be read; a name that is not valid Unicode (U+FFFD in its place, as everywhere); folders inside each other; and the memory, to the byte.

**Measured on C:,** with a new example, `crates/helper/examples/names.rs`. It prints numbers only. The probe did not fit: it needs an admin terminal, and this one goes through the prompt.

| | |
|---|---|
| Files and folders | 1,874,688 |
| Files of 1 MB or more | 39,281, with 93.5% of all bytes |
| `Before` without names | 44,992,512 bytes |
| `Before` with names | 47,531,311 bytes |
| The names | 2,538,799 bytes, under the limit of 30 MB |
| Time to make it | 180 ms, with the names |

**Checked:** fmt, clippy and all tests in both workspaces, and the WebAssembly build of `ntfs`, `arrivals` and `view`. CI was not waited for, as decided.

`README.md`, `LIMITS.md` and `docs/design.md` still say that no names are kept. That is for Stage 3.

---

# Stage 2 — Show Them

```
1. In ui/bridge/src/answer.rs, add the named files to GoneList: path, bytes, and a label where
   labels.rs has one. Same limit as the other lists (LONGEST_LIST), with the rest counted.
2. In ui/page, show gone files by name, largest first, with their old folder. Below it, the folders,
   for everything. Say plainly that both show the same total, so nobody adds them up. Replace
   "the names of gone files were not kept" in index.html with what is true now.
3. These rows don't lead to the map and have no "Show in Explorer": the file is not there. They must
   not look like the rows that can be clicked.
4. Names go in as text through safe(), as everywhere. "Copy as text" stays at one line for the
   comparison.
5. In the demo's second disk (crates/made-up), make sure that some gone files are over 1 MB, one is
   under it, and one was in a folder that is gone too. Update ui/demo/tests/questions.json and
   answers.json.

Verify: the tests of Stage 1, the demo build, node --test and the browser test in Chrome, with a new
check for the names. Look at it in light, dark, and at 360 pixels. Report what the page says, word
for word.
```

## Stage 2 Report

**Done. After "Read again", the window and the demo show gone files by name, with the path that they had, and below that all gone files by folder.**

**What the page says, word for word** (the demo):

> **Gone**
> 1.8 GB in 26 files
>
> **By name**
> Files of 1 MB or more, where they were at the first reading.
> 537 MB C:\Users\alex\Downloads\download-031.iso
> 388 MB C:\Users\alex\AppData\Local\Inkwren\app-2.0.0\resources.pak
> … (8 rows, then "Show 17 more", and at the end "188 KB in 1 other file")
>
> **By folder**
> The same total again, so don't add the two up. All gone files, also the small ones. If their folder is gone too, they count for the nearest one that is still there.
> 1.2 GB C:\Users\alex\Downloads 10 files
> 598 MB C:\Users\alex\AppData\Local\Inkwren 16 files
>
> What is gone has no place on the map. A file that a program replaced to save it is gone and new.

- **Both lists make up the same total.** The last line of the first one counts what is not in it: files under 1 MB, and those after the first 100.
- **If no gone file has a name,** "By name" and "The same total again…" are not there. If nothing is gone, there is only "nothing", without the two headings.
- **The rows are text and not buttons,** without the underline of the rows that can be clicked. They have no "Show in Explorer".

**The bridge** (`ui/bridge/src/answer.rs`): `gone` has `files` (path, bytes, and a label for a well-known place) and `other_files`. A gone file has no `item`, so the page can't ask about it. The limit is `LONGEST_LIST`, 100. "Copy as text" did not change.

**The demo's second disk did not need a change.** 25 of its 26 gone files take 1 MB or more, and one download takes 188 KB. 16 were in `app-2.0.0`, which is gone too. The tests now check this. In `answers.json`, only the three answers about a comparison changed, and `questions.json` did not.

**Tests:** a new one in `ui/bridge/tests/ask.rs` (the limit of 100, the rest, a label, and a name with `<b>` in it). More checks in `crates/made-up/tests/disk.rs`, `ui/demo/tests/answers.rs` and the browser test: the names, their order, the last line, that no row can be clicked or looks like it, and that the headings go when nothing is gone.

**Checked:** fmt, clippy and all tests in both workspaces (193 and 31), the WebAssembly build, the demo build (156,682 bytes as a download), 29 tests with `node --test`, and the browser test in Chrome 159 (11 parts pass, with Google's chromedriver). Looked at in light, in dark and at 360 pixels, where nothing is wider than the page. Firefox was not tried here: CI does that.

---

# Stage 3 — Coherence and Hand-off

```
1. README.md: "small and without names" is no longer true. Say which names are kept, that they are
   only in memory, and when they are gone. LIMITS.md: replace "What is gone has no name" with the
   1 MB limit and what is still shown by folder only. Search both and docs/ for other places.
2. Check the promise "keeps nothing" in PLAN.md against the new code. Change its words only if they
   no longer fit.
3. NOW.md: V12 in the table, "New for v0.6.0, not released yet" with this part, and the point under
   "Could be better" removed. Next is V13.
4. Run the full check set for both workspaces.

Verify: all checks green here, and CI and fuzzing green on the last commit. Report anything skipped.
Don't say that v0.6.0 is done: V13 to V15 are still to come.
```

## Stage 3 Report

**Done. The documents say which names are kept, and all checks pass here. v0.6.0 is not done: V13 to V15 are still to come.**

- **`README.md`:** the promise now says that a small part of the first reading is kept, with the names of files of 1 MB or more and of their folders, only in memory, and when it is gone: when the window closes, another drive is read, or the second reading fails. "Read again" says that gone files of 1 MB or more are listed by name.
- **`LIMITS.md`:** "What is gone has no name" is now "Small files that are gone have no name", with the 1 MB limit and what is still by folder only. A new point says that "gone" doesn't say why. "Saving by replacing is gone and new" was there already.
- **`docs/design.md`:** the rule about the gone list. Nothing else in `docs/` was about it.
- **`PLAN.md` did not change.** "Keeps nothing: no scan and no history is written" still fits, and so does "both are only in memory, and gone when it closes". Nothing new is written to the disk.
- **`NOW.md`:** V12 in the table, "New for v0.6.0, not released yet", the point under "Could be better" removed, and V13 is next. Under "Not proven yet": nobody has read again on C: in the window with this list.

**Checked here:** fmt, clippy, `cargo deny check` and all tests in both workspaces (193 and 31), the WebAssembly build, the demo build, 29 tests with `node --test`, and the browser test in Chrome 159.

**CI and fuzzing** run on the commit that has this report, so their result can't be in it. It is in the message of the merge.

**Skipped:** Firefox here (CI runs it), and a release build, as decided.

---

# After These Stages
- Reading again answers "what exactly was deleted?" for every file of 1 MB or more.
- **V13 inherits** the gone files with their folder of today, which is what pink on the map needs.
- Residue goes here, not into tickets.
- A comparison holds the names of all large files of the first reading, not only of the gone ones (2.5 MB on C:). It is not worth more code.
- Reading again on C: in the window, with this list, was not tried. V15's release needs that anyway.
- On `main`, `README.md` says which names are kept, but the published v0.5.0 keeps none and lists gone files by folder only. That is so until V15's release.
