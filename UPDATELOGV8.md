charlie

# WhatFilled — v0.4.0 2/3: What Kind of Files
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` first, then `PLAN.md`. V7 made the rows clickable and added the biggest new files. **The window says where something arrived, but not what it is.** The labels of V4 were meant to help, but on Charlie's C: only 1 of 26 places had one for 7 days (Stage 3 Report of V6), because most of what arrives is in places that no maker describes. The ending of a file's name says something about nearly every file, and it is in the list already. This log is 2 of the v0.4.0 set (V7 from the answer to the file → V8 what kind of files → V9 how full the drive is, and the release).

**A kind = one of a few plain groups, such as "Videos", that a file belongs to by the ending of its name.**

This log builds only the kinds of what arrived, and a click that lights one kind on the map. It does **not** build free space or a release (V9), kinds for the whole drive, or a list of kinds that people can change. It never looks into a file.

## Decisions
Proposed by Claude. Charlie chose the features and their order on 2026-12-20, and has not reviewed the details yet.

- **By the ending only.** Nothing is read from inside files, and the place does not count. So it can be wrong, and `LIMITS.md` says it.
- **About eight kinds,** in plain words. The first proposal: Videos, Pictures, Music and sound, Documents, Archives and disk images, Programs and games, Virtual disks, and Other.
- **"Games" can't be a kind of its own.** An ending can't tell a game from another program: `.pak` is in games and in browsers. So it is "Programs and games". In the chat of 2026-12-20, Claude had promised "games 59 GB". This is what is possible instead.
- **What is not clear goes to "Other".** For example, `.ts` is a video or source code. "Other" is always shown with its size and never hidden, also when it is the largest.
- **Measured before it is shown.** If "Other" is more than half of what arrived on Charlie's C:, for 7 and for 30 days, the list says too little. Then Stage 1 stops and asks, before anything is built on it.
- **Only what arrived.** "May have grown" gets no kinds, because the two answers stay apart.
- **A click lights one kind on the map, and changes nothing else.** The large answer, the bars, the lists and the copied text stay about everything, and a line above the map says what is lit and how to go back. A filter for the whole page would put a second number beside every first one. **This is the decision to look at first.**
- **No new colours.** Orange still means "arrived". Kinds are told apart by words and by the length of a bar.
- **Not in the command** and not in "Copy as text". The report has no room for eight more lines.
- Medium feature: four stages.

---

## Before Stage 1 (Charlie, once)
- Look at what a click on a kind does, above.
- V7 is merged. Create `updatelog/v8` from `main`.

**Stage 1 needs Charlie at the PC for one admin prompt.** The other stages don't.

---

# Stage 1 — The Kinds, and Whether They Say Enough

```
Build the list of kinds as pure logic, and measure it on Charlie's drive. Nothing is shown yet.

1. A module in crates/arrivals, beside labels.rs: the name of a file in, a kind out. Always an answer,
   "Other" if nothing fits. The same lints apply: no panics, no unsafe. crates/view has an enum `Kind`
   for blocks already, so find a name that can't be mixed up.
2. Choose the endings. Only take one if nearly every file with it is of that kind. Write down which
   ones were left out because they are not clear. No long catalogue: endings that are rare or always
   small change nothing.
3. Capitals don't matter. Names without an ending, names that start with a dot, names that end in a
   dot, and names that are only an ending must all give "Other" and never an error. A file with several
   names goes by the first one.
4. It is asked for every file on the drive, 1.5 to 2 million of them, so measure it. If it is worked
   out once, one byte for each file is enough.
5. The sum for each kind in a period, for all files that ByDate has in it. Together they are exactly
   the total of what arrived.
6. Measure on C:, with a probe beside the ones in crates/helper/examples/probe: for 7, 30 and 90 days,
   the share of each kind. Show Charlie the ten largest endings in "Other" on the screen only. The
   report gets shares and no names from the drive.
7. Apply the rule from the Decisions: if "Other" is more than half for 7 and for 30 days after one
   round of better endings, stop, report the numbers, and ask Charlie.

Verify: cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test; the wasm32 build;
cargo deny check. New tests: capitals, the strange names from 3, several names, every ending only once
in the list, and that the kinds add up to the total. Report the list, the shares and the time.
```

## Stage 1 Report

**Done. "Other" is about a third of what arrived on C:, so it stays under the limit of half, and V8 can go on. Nothing is shown yet.**

**Started before V7 was merged,** at the same time as V7's Stage 1, to save time. The branch starts at the commit with the three plans. `NOW.md` was left alone, because V7 changes it. The branch has to be rebased onto `main` when V7 is merged.

**Where it is:** `crates/arrivals/src/categories.rs`. In code a kind is a `Category`, because `crates/view` has a `Kind` already. `ByDate` keeps one byte for each entry, and `by_category` adds them up for a period.

**The shares on C:,** measured once, with 2.0 million files and folders:

| Kind | 7 days | 30 days | 90 days |
|---|---|---|---|
| Programs and games | 53.6% | 52.6% | 47.8% |
| Virtual disks | 7.6% | 6.1% | 14.0% |
| Archives and disk images | 3.5% | 3.1% | 2.4% |
| Pictures | 0.7% | 1.9% | 2.0% |
| Videos, music and sound, documents | 0.0% | 0.0% | 0.0% |
| **Other** | **34.7%** | **36.2%** | **33.9%** |
| All of it | 77.5 GB | 95.9 GB | 135.6 GB |

**One round of better endings came after that:** `rmeta`, `o`, `vsix` and `asar`, all parts of programs. Worked out from the same measurement, and not measured again, "Other" is then about 23%, 27% and 27%. V9's Stage 3 measures it again.

**The list** has 106 endings. The ones that were left out because they are not clear are written above it, with the reason. The most important one is `sys`: most are drivers, but the hibernation file and the page file are much larger, and they are no programs.

**The time**
- On C:, the first version needed 208 ms for all names, of 452 ms for sorting by date. One other build was running when the probe started, and none at the end.
- The lookup was then made faster. With 2 million made-up names, spread out in memory, it went from about 360 to 200 ms. The new one was not measured on C:. This is added to the time until the window can be used, which was about half a second, so Stage 3 should look at it.
- Adding up one period took at most 2 ms.

**What to know before Stage 2**
- **This is the drive of a developer.** Programs and what is left from building them are more than half, and there are hardly any videos, pictures or documents. On another drive it can look very different.
- **Names that start with a dot are always "Other",** as the plan says, so also `.hidden.mp4`. That keeps out the `._clip.mp4` files that a Mac leaves behind.

**What differs from the plan**
- The probe is an example of its own, `crates/helper/examples/kinds.rs`, and not a part of `probe`. This way only the helper runs as admin, and nothing is written to the disk.
- It prints endings only if they are short and plain, because a long one can be a piece of a name. They were shown in the chat, and not only on Charlie's screen.
- `whatfilled-arrivals` is a new dev dependency of the helper, for this example. The helper program does not get it.

**Checks:** format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 179 tests with Rust, the demo build and `node --test`. All pass. CI has not run yet.

---

# Stage 2 — Show Them

```
Show what kind of files arrived in the chosen period.

1. ui/bridge: the kinds with their files and bytes, in the answer to `lists`, largest first. Kinds
   without any files are left out, and "Other" is always last.
2. ui/page: a short section for them, as rows with the size, the words and a flat orange bar for the
   share. Decide with a look at the page whether it stands above the two lists or inside "Arrived".
   It must be clear that this is the same total as "Arrived", told in another way.
3. One quiet sentence says that this goes by the endings of names.
4. It follows the period as the lists do: after the slider rests, and never for an old period.
5. Nothing arrived: no section. Only one kind: it must not look silly.
6. crates/made-up: check what the demo shows. Its game is made of .pak files and its photos are .tif.
   Only change the disk if a kind can't be seen at all, because answers.json and the pictures depend
   on it.
7. Look at it in light, dark, a contrast theme and at 360 pixels, and with a screen reader's view of
   the page (names and roles).

Verify: the full check set for both workspaces, the demo build, and node --test for
ui/demo/tests/demo.test.mjs and ui/page-tests/*.test.mjs. New tests: the order, "Other" last, the sum,
nothing arrived. crates/cli/tests/report.txt must still fit all sides, and the text of the command must
not change.
```

## Stage 2 Report

**Done. "Arrived" now says what kind of files arrived, such as "38.7 GB Videos", each with an orange bar for its share.**

**Before this stage,** `main` with V7 was merged into this branch, and so was V9's Stage 1, because Charlie wanted to go on from both together. So merging V8 also brings V9's Stage 1 to `main`.

**Where it stands:** inside "Arrived", between the total and the two views "Folders" and "Files". Above both lists, it would have looked like a third answer, beside what arrived and what may have grown. Under the total, it can only be read as that total. One quiet line below says "The same files by kind. This goes by the endings of their names, so it can be wrong."

**How it works**
- The answer to `lists` has `kinds`: the words, the files and the bytes, the largest first, "Other" always last, and none without files. The words come from `Category::words`, so they are written down once.
- It comes with the lists, so it follows the period as they do.
- The bar is the share of everything that arrived, on a grey track. It is never too small to see, as on the map.

**The special cases**
- **Nothing arrived:** no rows and no line.
- **Only one kind:** the row has no bar, because a full one would say nothing.
- **Only "Other":** it is shown too, because the Decisions say that it is never hidden.

**The demo was not changed.** All eight kinds can be seen there, with all files chosen. For the last 7 days these are seven, all but "Virtual disks". The photos from the camera are `.raw`, so they are in "Other": that ending is one of those that are not clear.

**Looked at** in Chrome, in light, dark, a contrast theme and at 360 pixels, also with one kind and with nothing. A screen reader gets a list with a name, "What kind of files arrived", and each row as its size and its kind. The bar has no text, because the size says it.

**Checks:** the full check set for both workspaces with 187 tests in Rust, the demo build, `node --test`, and the browser test in Chrome. All pass. New tests: the order, "Other" last although it is the largest, the sum, only "Other", and nothing arrived. `report.txt` has the kinds in its answer, and its text is the same as before. CI has not run yet.

---

# Stage 3 — Light One Kind on the Map

```
A click on a kind lights only its files on the map.

1. The `light` question gets an optional kind. Without one, the answers are the same as before.
   Layout::light counts the files outside of the period when those are fewer. That shortcut gives the
   wrong answer for one kind, so it needs its own way.
2. It has to follow the slider as before. Stage 3 of V6 measured 17 ms in the middle and 53 ms at
   worst on C:. Measure with crates/view/examples/speed.rs, for 1.5 million files and 5 years.
3. ui/page: the row of the kind is a button that stays pressed. A line above the map says what is lit
   and how much, such as "Only videos are lit: 38.7 GB", with a button to show everything again. A
   second click on the row does the same.
4. The large answer, the bars, the lists, the biggest day and the copied text don't change. The blue
   stripes of "may have grown" stay too.
5. The texts in the blocks say how much arrived. With a kind chosen, they must not be read as the
   whole. Find the words for this, also for "arrived" in the details.
6. If the period changes, the kind stays chosen. If nothing of it arrived then, the line says so.
7. Colour is not the only sign, the focus is not lost, and a screen reader hears the change once.

Verify: the full check set as in Stage 2. New tests: one kind in short and in long periods against a
plain count of every file, a kind with nothing in the period, and no kind gives the old answers. Add
the click to the browser test, which runs on CI. Report the times, before and after.
```

## Stage 3 Report

**Done. A click on a kind lights only its files on the map. The line above the map says "Only videos that arrived are lit: 38.7 GB on C:", with "Show everything" beside it.**

**How it works**
- The `light` question takes a kind, in the words of the answer to `lists`. The answer then has `of_kind` in addition: the total on the drive, and the bytes in each block. Everything else in it is the same as without a kind, and a test compares the two.
- The files of the kind are counted one by one, without the shortcut that counts the files outside of the period.
- The kind of each file now stands beside its date, and not in a list of its own. So the files of one kind are found in one go, and it takes no more memory: 101 MB instead of 102.

**What the page says**
- **The line above the map** is the key of the map: where it said "Arrived" beside the orange square, it now says what orange means. So it needs no space of its own. At 360 pixels it takes one or two lines more, and the map moves down by that.
- **If nothing of the kind arrived:** "Nothing is lit, because no videos arrived in the last 24 hours". The kind stays chosen.
- **In the blocks** it says "38.7 GB lit", and not "arrived".
- **In the details** both are there: "58.9 GB arrived in the last 7 days, none of it videos." A file of another kind says: "It is not lit, because only videos are."
- **The large answer, the bars, the lists, the biggest day, the copied text and the blue stripes** don't change.

**A click on a kind scrolls to the map** if a part of it can't be seen, as every row of a list does. Without that, nothing would seem to happen. The focus stays on the row. A second click on it, or "Show everything", lights all again. After "Show everything" the focus is on the map, because that button is gone.

**A screen reader** gets the rows as buttons that are pressed or not, and hears one sentence after a click. The line above the map is not read out by itself, because it changes with every step of the slider. For the same reason, what arrived in the chosen block is now read out when the block is chosen, and no longer at every step. This was checked by the names, roles and states that Chrome gives, and not with a screen reader.

**The times,** with `crates/view/examples/speed.rs`: 1.75 million files in 5 years, about 22,000 blocks, the longest of 9 times. The example now has five years, and names with endings. "Other" is three of eight files, the most that a kind can have there.

| Period | Before | Without a kind | Videos | Other |
|---|---|---|---|---|
| 7 days | 1 ms | 1 ms | 2 ms | 2 ms |
| 30 days | 2 ms | 2 ms | 3 ms | 4 ms |
| A quarter of the time, in the middle | 23 ms | 23 ms | 29 ms | 35 ms |
| Half of the time | 41 ms | 44 ms | 57 ms | 59 ms |
| All | 8 ms | 8 ms | 35 ms | 55 ms |

So at worst it takes about 15 ms more than before, and the page only ever asks for the newest period. The first version, without the kind beside the date, needed up to 93 ms. Not measured on C: yet: that is in V9's Stage 3.

**Looked at** in Chrome, in light, dark, a contrast theme and at 360 pixels, with "Videos" chosen.

**Checks:** the full check set for both workspaces with 189 tests in Rust, the demo build, `node --test`, and the browser test in Chrome, which now has the click. All pass. New tests: every kind in short and long periods against a plain count of every file and folder, a kind with nothing in the period, an unknown kind, and no kind. CI has not run yet.

---

# Stage 4 — Coherence + Verify

```
Check that the kinds agree with everything else, and write them down.

1. Run the full check set for both workspaces, and wait for CI and fuzzing.
2. Walk through the demo with the mouse and with the keyboard only: choose a kind, go into a folder,
   click a row, move the slider, choose the biggest day, copy as text, and go back. Every number on
   the page must say what it is about.
3. LIMITS.md: kinds go by the ending of the name only, and what that means.
4. docs/design.md: the place of the section, the pressed row and the line above the map.
5. README.md waits for V9. NOW.md: V8 is done, with the shares from Stage 1 and what is open.

Verify: the full check set; CI green. Report anything that was skipped and why.
```

## Stage 4 Report

**Done. The kinds agree with everything else on the page, and they are written down.**

**The walk through the demo,** once with the mouse and once with the keyboard only, in Chrome, by a script that printed every number on the page after each step: chose a kind, went into a folder and out, clicked a row and went back to the list, moved the slider, chose the biggest day, opened the text, and lit everything again. The large answer, the lists and the copied text were about all files all the time, and the line above the map always said what was lit.

**What it found, and what was changed**
- "58.9 GB arrived in the last 7 days, 58.9 GB of it programs and games" now says "all of it programs and games".
- With nothing of the kind in the period, a screen reader heard "lit on the map: 0 bytes". It now hears the same sentence as the one above the map: "Nothing is lit, because no videos arrived on Dec 15".

**With the keyboard,** the kinds are 12 Tabs away from the top of the page. The rows below them are now 7 Tabs further away than before, one for each kind. After a click on a kind, the page shows the map, and the focus stays on the row, which can then be out of sight. The next Tab brings it back.

**CI failed once, on Stage 3,** in two places of the browser test, both only in Chrome and both because the test was too fast:
- The new test for the kinds clicked the next period before the lists of the last one were there.
- The test for "Copy as text", which is from V6, read the box before the browser had said that it was closed.

Both now wait for what they check. Nothing in the page was wrong. Fuzzing was green.

**Written down**
- `LIMITS.md`: kinds go by the ending of the name only, and what that means.
- `docs/design.md`: the place of the kinds, the pressed row, and the key above the map.
- `NOW.md`: V8 and V9's Stage 1, the shares from Stage 1, and what is open.

**Skipped, and why**
- `README.md` and the two pictures of the demo wait for V9, as planned.
- The window itself was not opened with the kinds. It has the same page as the demo, and V9's Stage 3 tries it on C:.
- Firefox runs on CI only.

**Checks:** the full check set for both workspaces with 189 tests in Rust, the demo build, `node --test`, and the browser test in Chrome, several times in a row. All pass.

---

# After These Stages
- The window answers "what filled it?" in words that need no path, such as "Videos 38.7 GB".
- V9 adds how full the drive is, tries all of v0.4.0 on a real drive, and releases it.
- Not planned: kinds for the whole drive, own kinds, and a look inside of files.
