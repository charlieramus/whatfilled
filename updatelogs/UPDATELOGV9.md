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

**Done. The first screen says how full each drive is, such as "44.3 GB free of 459.9 GB". The answer, the command and the copied text don't have it yet.**

**Started before V7 and V8 were merged,** to save time. The branch starts at the commit with the three plans, and changes no file that V7 had changed by then, or V8's Stage 1. `NOW.md` was left alone. The branch has to be rebased onto `main` when V8 is merged.

**How it works**
- `space` in `crates/helper/src/windows.rs` asks Windows with `GetDiskFreeSpaceExW`, and takes all of the free space, not only what this user may use. The words are made by `space` in `ui/page/text.js`.
- **Only drives that can be read are asked.** The others show their reason in the same place, and a network drive that doesn't answer can't hold up the list.
- **If Windows doesn't know it,** or if the numbers make no sense, nothing stands beside the drive, and it can still be read.
- **A screen reader** gets the text together with the button. The same now goes for the reason beside a drive that can't be read.
- The part that keeps Windows from asking for a disk is now a function of its own, because both questions need it.

**A limit of Windows' answer:** if an administrator limits how much each user may store, Windows gives that limit as the size of the drive. If more is free than that, nothing is shown. Otherwise the size shown is the limit. This is rare on a PC at home.

**Measured on C:**
- **Explorer** has the same size to the byte. Its free space was 184 KB lower, asked a moment later.
- **The time:** the list with the space took under 1 ms, also the longest of 50 times. No difference to the list alone can be seen.

**The helper program did not change:** `main.rs` and `message.rs` are the same, the program has the same size as before, and the new call is not in it.

**Looked at** in Edge without a window, with made-up drives: one that is full, one without an answer, and one that can't be read. In dark, light and a contrast theme, at 820 and at 360 pixels.

**Not tried:** a card reader without a card, a locked BitLocker drive and a network drive, because this PC has only C:. The window was compiled and its tests ran, but it was not opened.

**Checks:** format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 175 tests with Rust, the demo build and 25 tests with `node --test`. All pass. CI has not run yet.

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

**Done. The page, the command and the copied text say how full the drive is, such as "99.5 GB free of 500.0 GB" for the made-up disk.**

**Before this stage,** the branch was moved forward to `main`, which has V7, V8 and this log's Stage 1. Nothing had to be rebased.

**Where it stands**
- **On the page:** one small grey line above the large answer, "C: 99.5 GB free of 500.0 GB". Below the answer, it could be read as a result of what arrived.
- **The line at the bottom stays,** "C: has 400.5 GB in 4,345 files". It is the only place with the sum of all files. On a real drive, the two don't add up exactly, so they are far apart, and nothing on the page compares them.
- **In the command and in "Copy as text":** the second line, under "C: since ...".
- **No bar.** A thin grey one was tried in light and dark. Right above the large answer, it looked like a bar for "120.0 GB arrived", and the line says the same.

**How it works**
- The window and the command ask Windows when the list is finished, next to the date. `Session::new` in `ui/bridge` gets the two numbers from outside, or nothing, and the answer to `drive` has them as `space`. The helper did not change.
- **If Windows doesn't know it,** the line is left out on all sides, and everything else stays the same.
- **The demo** works it out: the size of the made-up disk without all of its files.

**What differs from the plan:** in the copied text of a period with an end, the line says "now": "14.2 GB free of 476.0 GB now". Below "from Dec 3 until Dec 10", it could be read as how full the drive was then. The command has no such periods.

**The longest report** has 29 lines, with every kind of gap in it. The test now has all of these and checks for exactly 29. Before, it had only one of the three gaps.

**Looked at** in Chrome without a window: light, dark, a contrast theme, 360 pixels, without the numbers, a full drive ("0 bytes free of 476.0 GB") and an empty one. Nothing is wider than the page. The line moves the map down by 21 pixels.

**Checks:** format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 190 tests with Rust, the demo build, 26 tests with `node --test`, and the browser test in Chrome. All pass. New tests: with and without the numbers in the answer, the command and the copied text, a full and an empty drive in the words that both sides share, and that the demo's numbers fit its files. The window was compiled and its tests ran, but it was not opened: that is Stage 3. `/verify` passes all its tests, but ends in "UNMAPPED": `ui/bridge/examples/speed.rs`, which only measures, has no test of its own. CI has not run yet.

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

**Done. Charlie accepted two admin prompts and tried everything new on C: (416.0 GB in 1.6 million files). It all works, and it feels "pretty good". Two things were changed after that: where the free space stands, and how the page shows that only one kind is lit.**

**What Charlie said**
- **Rows:** they work perfectly, and so does "Show in Explorer".
- **Biggest files:** they show something different than the folders.
- **Kinds and slider:** they work. But after a click on a kind, it is somewhat unclear that the whole map changes to that kind.
- **Free space:** it is right. But above the large answer it is distracting, and could be put together with the line below it.
- **Does it still feel bare?** No, rather almost too crowded with text. But it is a lot of data, and most of the text is names of files, so it is fine, above all for the people that it is made for.

**Changed after that**
- **The free space** is now in the line under the answer: "In 611 files on C:, which has 99.5 GB free of 500.0 GB." This changes the place from Stage 2, and there is one line less. The plan says that it must not look like a result of what arrived. "Which has" is about the drive, and not about the files. If nothing arrived, it says "C: has 99.5 GB free of 500.0 GB."
- **One kind:** the note above the map, "Only videos that arrived are lit: 38.7 GB on C:", now looks like the pressed button that was clicked, black with white letters. In a contrast theme, it has a frame.
- Charlie has not seen these two yet. They were made on the made-up disk.

**How full, beside Explorer:** before and after reading, the size is the same to the byte, and the free space was less than 0.3 MB away. Windows' numbers make 419.8 GB in use, and all files are 416.0 GB. `LIMITS.md` says why.

**Kinds:** the shares of what arrived

| | 7 days | 30 days | 90 days |
|---|---|---|---|
| "Other" now | 22.4% | 25.9% | 26.5% |
| "Other" in V8, measured before the last four endings | 34.7% | 36.2% | 33.9% |
| "Other" in V8, worked out with them | 23% | 27% | 27% |
| Programs and games | 67.3% | 64.2% | 56.6% |
| Virtual disks | 6.6% | 5.4% | 12.9% |
| Archives and disk images | 3.0% | 2.7% | 2.2% |
| Pictures | 0.6% | 1.7% | 1.8% |
| Videos, documents, music and sound | 0.0% | 0.0% | 0.0% |
| All of it | 89.3 GB | 107.7 GB | 147.4 GB |

**Biggest files:** for 7 and 30 days, 7 of the first 8 files are in one of the first 8 places, and for 90 days 6. The first 8 files are 12 to 17% of what arrived, and the whole list of 100 is 26 to 30%.

**The command and "Copy as text"** for the same period, since a midnight: 24 lines each, with the free space as the second one, and 23 are the same. The other one has the total, 89.3 GB in 342,349 files in the window and in 342,353 in the command, which read the drive a minute later.

**Measured,** beside Stage 3 of V6

| | V6 | Now |
|---|---|---|
| From the click to the answer, with the prompt | 40 s | 29 s |
| Most memory, everything together | 886 MB private, 1,071 MB working sets | 924 MB private, 1,084 MB working sets |
| Most of each | helper 419, window 544, WebView2 238 MB | helper 463, window 570, WebView2 288 MB |
| The window stopped responding | never, in 418 samples | never, in 304 samples |
| Slider to the next picture, 60 steps | median 17 ms, worst 53 ms | median 19 ms, worst 28 ms |
| The same with "Other" lit | | median 16 ms, worst 21 ms |
| Going into a folder | median 54 ms, 6 folders | 28 ms, only 2 folders |
| The two lists | 54 ms for a day, 515 ms for 8 years | 96 ms for a day, 627 ms for 8 years |

- **Lighting one kind** takes 12 ms instead of 7, and 18 at worst. That can't be seen on the slider.
- **The memory is a little over the "about 900 MB"** in `README.md` and `NOW.md`. The drive has roughly 100,000 files more than in V6. Stage 4 has to change that number.
- **The lists are slower** because they have the biggest files and the kinds now. They wait until the slider rests.

**Verify:** format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 190 tests with Rust, the demo build, 26 tests with `node --test`, and the browser test in Chrome with both changes in it. All pass. CI and fuzzing are green for Stage 2 (`f28f927`). Looked at in light, dark, a contrast theme and at 360 pixels, with one kind, without one, and with nothing arrived.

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

**Done, except for items 7 and 8: the release waits for Charlie's word, and the second person for a person with time. Nothing is merged, tagged or published. The trial `v0.4.0-rc.1` is a draft that only Charlie can see.**

**1. The full check set from a fresh clone** of the trial commit (`b2f8348`): format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 190 tests with Rust, the demo build, 26 tests with `node --test`, and the browser test in Chrome. All pass. After that clone, only this report changed.

**2. Version 0.4.0** in both workspaces, and in all three lock files. In those, only our own 16 entries changed.

**3. The documents**
- **`README.md`:** the lists that lead to the map, the biggest new files, the kinds, how full the drive is, the new line in the example of the command, and the name of the zip. The memory is now "up to about 950 MB", because Stage 3 measured 924.
- **`LIMITS.md`:** where the free space comes from, that it is from the moment of reading, and what a limit for each user does to it. "Other" is about a quarter now, and not a third.

**4. The two pictures** are new, and their descriptions name the free space. They have the same size as before.

**5. `NOW.md`** has V7 to V9 as done, what Charlie said, and what is open. `PLAN.md` didn't have to change.

**6. The trial of the release**
- All of CI ran first and is green, with the browser test in Firefox and Chrome.
- **Start test** on GitHub's Windows: the window read that PC's C: and had the answer after 20 s. Without WebView2, the message came at once.
- **Downloaded again:** the checksum is right, `gh attestation verify` passes and names the trial commit, and Defender finds nothing. The zip has 131 files and 3.3 MB. The window from it starts and closes here, and has the same size and free space as Explorer.
- **WebView2 was updated** since v0.3.0, from 159.0.4402.55 to 159.0.4402.72. So its connections were measured again, with two times 8 windows that nobody clicked in, for 10 minutes each, the second time with the program of the trial: none made a connection. This looks at the open TCP connections about once a second, so a very short one could be missed. No window in this test had read a drive.

**7. The release, 8. the second person: not done yet.** Nothing went to winget, as planned.

**Skipped:** the published zip and the public demo can't be checked before they are published. Charlie has not seen the two changes from the end of Stage 3 in the window. A real screen reader, a phone and Safari were not tried. `/verify` fails in one test, `the_real_helper_stops_when_nobody_wants_the_list`: it sets `CI`, and with that this test wants admin rights. Without `CI`, it passes but tests nothing. On GitHub it has the rights, and passes.

**CI of Stage 3** (`84ee684`): CI and fuzzing are green. The CI result of this commit is not in here, but the trial commit has the same code. The temporary branch for the trial is deleted.

**Afterwards, on Charlie's word (item 7):** merged as `c244d92` after CI and fuzzing were green on the last commit, and green again on the merge, with the demo. Tagged `v0.4.0`. The release workflow failed once in its start test, because Docker was not running on GitHub's Windows machine, so the test without WebView2 could not start. The window's own test had passed. The failed jobs were run again and passed. The draft passed its checksum, `gh attestation verify` named the merge commit, Defender found nothing, and `whatfilled.exe` from it says 0.4.0. **v0.4.0 is published since 2026-12-20.** Its public zip is the same as the checked draft, to the byte, and passes `gh attestation verify`. **The public demo** has the same page as the merge, and in Chrome it shows the free space under the answer, the kinds, the two views and the new note above the map, and has the free space in the copied text. Still open: item 8, the second person.

---

# After These Stages
- The window says how full the drive is, what filled it, what kind of files those are, and leads to each one.
- **Next is v0.5.0:** read again and compare, then a real installer with an entry in the Start menu, and then winget.
- **Read again and compare** keeps the first reading in memory only, and both are gone when the window closes. So it fits "It keeps nothing". It needs its own look at memory, because `Reading::start` drops the old list first, so that there is never memory for two.
- Still deferred: SignPath until people use it, the USN journal and the backup checker (see `PLAN.md`). Not planned: saved scans.
