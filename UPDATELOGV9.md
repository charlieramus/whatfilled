charlie

# WhatFilled — v0.4.0 3/3: How Full It Is, and Release
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` first, then `PLAN.md`. V7 and V8 are merged and not released. **The app never says how full the drive is,** although a full drive is the reason why people open it. The only total is a quiet line at the very bottom (`#size` in `ui/page/index.html`), and it counts files, not space. Windows gives the free space of a drive to any normal user. The other calls to Windows of this kind are in `crates/helper/src/windows.rs`, in the part that runs without admin rights. This log is 3 of the v0.4.0 set (V7 from the answer to the file → V8 what kind of files → V9 how full the drive is, and the release).

**How full = the free space and the size of the drive, as Windows gives them at the moment when the drive was read.**

This log builds only that, and release `v0.4.0`. It does **not** build warnings, forecasts ("full in 12 days"), advice on what to delete, an installer, or reading again to compare. The last two are v0.5.0.

## Decisions
Proposed by Claude. Charlie chose the features and their order on 2026-12-20, and has not reviewed the details yet.

- **Asked by the window and the command, not by the helper.** It needs no admin rights, so the program that has them does not get one line more, and the messages in the pipe stay as they are.
- **In two places in the window:** beside each drive before reading, because it helps to choose, and near the large answer afterwards.
- **The words:** "14.2 GB free of 476.0 GB". No red, no warning and no percent alone.
- **Free space is not an answer about the period.** It is about now, so it must not stand where it could be read as "because of these 48.6 GB".
- **Used space and the files don't match exactly,** because folders and NTFS's own bookkeeping take space too. `LIMITS.md` says so already. The page doesn't show a difference as if it were a discovery.
- **Also in the command and in "Copy as text",** as one line under the first one. It is the first thing that somebody who helps would ask. The longest report then has 29 lines, of the 30 that fit. **This is the decision to look at first.**
- **If Windows doesn't know it, the line is left out.** It never stops a reading, and the list of drives never waits long for it.
- **winget waits for v0.5.0.** The package of now is a zip without an entry in the Start menu, and changing the kind of installer later can stop updates for those who have it. Charlie agreed to this order on 2026-12-20. `scripts/winget` stays at v0.3.0 and is not sent.
- **SignPath waits** until some people use WhatFilled.
- Medium feature, with a release: four stages.

---

## Before Stage 1 (Charlie, once)
- Look at the line in the command and in the copied text, above.
- V8 is merged. Create `updatelog/v9` from `main`.

Stage 3 needs Charlie at the PC, for admin prompts and to look at the real answer. In Stage 4, the merge and the release wait for Charlie's word.

---

# Stage 1 — Ask Windows

```
Get the free space and the size of a drive, without admin rights. Only the list of drives shows it yet.

1. crates/helper/src/windows.rs: a function that gives both for a drive letter, or an error. It is in
   the library part, where `drives` is, and the helper program must not use it. Follow the rules of
   that file: a reason beside every unsafe call, and no window that asks for a disk.
2. Windows gives two numbers for free space: all of it, and what this user may use. Take all of it,
   because the page is about the drive.
3. The numbers come from outside: more free than there is in total must not lead to nonsense.
4. ui/app: `drives` passes them on, and the first screen shows them beside each drive. Try a card
   reader without a card, a locked BitLocker drive if there is one, and a network drive. The list must
   come as fast as before. Report what could not be tried.
5. Sizes look as everywhere else (`size` in ui/page/text.js), and are the ones that Explorer shows.

Verify: the full check set for both workspaces. New tests: the C: of the test computer gives numbers
that make sense, and a letter without a drive gives an error. Compare with Explorer. Report that the
helper program did not change.
```

## Stage 1 Report

_Pending._

---

# Stage 2 — Show It With the Answer

```
Show how full the drive is, on the page, in the command and in the copied text.

1. ui/bridge: Session::new gets the space from outside, or nothing, and the answer to `drive` passes
   it on. The window asks Windows when the list is finished, so that it belongs to the same moment.
2. ui/page: one quiet line near the top. Decide together with the line at the bottom, "C: has ... in
   ... files": one of the two places may be enough. Try a thin flat bar in grey, and leave it out if
   the line says it as well. Follow docs/design.md.
3. The command: one line under the first one, and nothing if Windows doesn't know it.
4. "Copy as text" has the same line. crates/cli/tests/report.txt keeps all sides the same, so it gets
   the line too, and a case without it is tested.
5. The demo has a made-up disk of 500 GB. Its free space has to fit its files, worked out and not
   written down twice.
6. Look at it in light, dark, a contrast theme and at 360 pixels.

Verify: the full check set for both workspaces, the demo build, and node --test for
ui/demo/tests/demo.test.mjs and ui/page-tests/*.test.mjs. New tests: with and without the numbers on
all three sides, a full drive, an empty drive, and at most 30 lines in the longest report.
```

## Stage 2 Report

_Pending._

---

# Stage 3 — All of v0.4.0 on a Real Drive

```
Charlie uses everything new on C:. Nothing from the drive goes into a report: no names and no copied
text, only counts, sizes, times and what Charlie says.

1. Build the release programs and start the window. Charlie accepts the prompt.
2. Rows: from the large answer to a file in Explorer, for a folder, a large file and a small file.
   Does the way back work, and did Charlie have to search?
3. Biggest files: do they say something that the folders did not?
4. Kinds: the share of "Other" for 7, 30 and 90 days, beside the numbers of V8. Is a kind wrong in a
   way that matters? Click one, and move the slider.
5. How full: compare with Explorer, before reading and after.
6. The command and "Copy as text" for the same period: the same, except for what changed in between?
7. Measure as in Stage 3 of V6, and compare: from the click to the answer, memory, the slider with and
   without a kind, going into a folder, and the lists.
8. Ask Charlie one question at the end: does it still feel bare, and where?

Verify: the full check set. Report the numbers, and what Charlie said.
```

## Stage 3 Report

_Pending._

---

# Stage 4 — Coherence + Release

```
Check that the programs, the demo, the documents and the claims agree, then release v0.4.0.

1. Run the full check set for both workspaces from a fresh clone.
2. Version 0.4.0 in both workspaces, and in all lock files with our own entries.
3. README.md: the new features in a few words, the example of the command with its new line, and the
   name of the zip. LIMITS.md: read all of it against what the app does now.
4. Make the two pictures of the demo again, and their descriptions.
5. NOW.md: V7 to V9 are done, with what is open. PLAN.md if a decision changed.
6. A trial of the release with workflow_dispatch: checksum, attestation, Defender, and the start test.
   If WebView2 was updated since v0.3.0 (159.0.4402.55), measure its connections again as in Stage 6
   of V3.
7. When Charlie says so, and not before: merge, tag v0.4.0, publish the draft, and check the
   published zip and the public demo.
8. The test with a second person, with v0.4.0, if it has not happened yet. What stops them is fixed
   before v0.5.0 starts.

Nothing goes to winget in this log.

Verify: the full check set; CI green; the published zip passes the checksum and
`gh attestation verify`; the demo has all new features. Report anything that was skipped and why.
```

## Stage 4 Report

_Pending._

---

# After These Stages
- The window says how full the drive is, what filled it, what kind of files those are, and leads to each one.
- **Next is v0.5.0:** read again and compare, then a real installer with an entry in the Start menu, and then winget.
- **Read again and compare** keeps the first reading in memory only, and both are gone when the window closes. So it fits "It keeps nothing". It needs its own look at memory, because `Reading::start` drops the old list first, so that there is never memory for two.
- Still deferred: SignPath until people use it, the USN journal and the backup checker (see `PLAN.md`). Not planned: saved scans.
