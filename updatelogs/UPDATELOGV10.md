charlie

# WhatFilled — v0.5.0 1/2: Read Again and Compare
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` first, then `PLAN.md`. `v0.4.0` is published. **"May have grown" can only guess.** One reading shows that a large file was changed in the period, but not by how much, so a virtual disk that grew by 20 GB and one that grew by 2 KB look the same. A second reading of the same drive, while the window is still open, can measure it exactly. Right now it can't happen: `Reading::start` in `ui/app/src/reading.rs` drops the last `Session` before it reads, so that there is never memory for two lists. This log is 1 of the v0.5.0 set (V10 read again and compare → V11 an installer with an entry in the Start menu, the release, and winget).

**A comparison = what changed on one drive between two readings in the same open window: what is new, what is gone, and what grew or shrank, measured to the byte.**

This log builds only that, in the window and the demo. It does **not** build saved scans, a comparison after the window was closed, a comparison of two drives, reading again in the command, an installer, or a release. The installer and the release are V11. Saved scans are on the "Won't do" list.

## Decisions
Proposed by Claude on 2026-12-20. Charlie chose the feature and its place in v0.5.0, and has not reviewed the details yet.

- **Memory only, and gone when the window closes,** as decided on 2026-12-20. Also gone when another drive is read, or on "Back to the start". Nothing is written to the disk, so "It keeps nothing" stays true.
- **The first reading is kept small, not whole.** Before the second reading starts, the window keeps for each file only its record, its sequence number, its folder, and its sizes, and then drops the first list as now. That is about 32 bytes for each file, roughly 60 MB for C:, instead of a second list of about 450 MB. The names of the first reading are not kept.
- **Files are matched by their record and its sequence number,** not by their path. So a file that was renamed or moved is not new or gone. A record that NTFS used again for another file has a new sequence number, and counts as gone and new.
- **What is gone is shown by its folder,** such as "2.1 GB gone from C:\Users\me\Downloads", because its own name was not kept. If its folder is gone too, the nearest folder that is still there.
- **A third answer, kept apart.** "Arrived" and "may have grown" stay as they are, and are never added to the comparison. The comparison is about the time between two readings, not the period of the slider, so it has its own place and its own words. **This is the decision to look at first.**
- **Windows' free space before and after** stands beside it, such as "4.2 GB less free than at 14:02". The files and the free space won't match exactly. `LIMITS.md` says why already, and the page doesn't show the difference as if it were a discovery.
- **Only the same drive.** The same letter is not enough: a USB stick can be swapped. The volume's serial number has to match too, or it is a new first reading.
- **"Copy as text" gets a short block for it. The command does not,** because it reads once and ends. `crates/cli/tests/report.txt` keeps the rest the same on both sides.
- **The demo** gets a second made-up disk, the first one with some changes, so that the comparison can be tried in the browser.
- **What stops the second person comes first.** Stage 1 is for that, and can be empty.
- Medium feature: six stages.

---

## Before Stage 1 (Charlie, once)
- **The test with a second person, with `v0.4.0`,** if it has not happened yet. Write down what stopped them, or confused them, in `NOW.md`. Also watch for the two things in its "Not proven yet": that the lists can be clicked, and that a click on a kind changes the whole map.
- Look at the decision about a third answer above.
- The branch is `updatelog/v10`, from `main`. V11 gets its own branch after this one is merged.

Stage 5 needs Charlie at the PC, for admin prompts and to change some files between two readings. No other stage needs admin rights.

---

# Stage 1 — What the Second Person Found

```
Fix what stopped the second person, or confused them, before anything new is built. NOW.md has the
list, from the test with v0.4.0.

1. Read what was written down. Nothing from their drive goes into a report or a test: no names, only
   what happened and where on the page.
2. For each point: what is the smallest change that would have helped them? Prefer a better word or a
   better place to a new control. Follow docs/design.md.
3. The two things that NOW.md said to watch for: that the lists can be clicked, and that a click on a
   kind changes the whole map. Change them only if the person had trouble with them.
4. What can't be fixed in a small change goes into NOW.md as open, with a reason.
5. If nothing stopped them, change nothing, and say so in the report.

If the test has not happened yet, stop here, report that, and ask Charlie whether to go on without it.

Verify: the full check set for both workspaces, the demo build, node --test, and the browser test in
Chrome. Look at every change in light, dark, a contrast theme and at 360 pixels. Report each point,
what was changed for it, or why not.
```

## Stage 1 Report

**Nothing changed: the test with a second person has not happened yet.** `NOW.md` still says "Nobody but Charlie has used it", and has no list of what stopped anyone. As the stage says, I stopped and asked Charlie, who chose to go on without it.

- **No point to fix,** so no file of the app, the demo or the documents changed. Only this report did.
- **The two things to watch for** stay as they are, and stay open in `NOW.md`: that the lists can be clicked (11 and 12 Tabs away), and that a click on a kind changes the whole map. They are changed only if a person has trouble with them.
- **The test is still owed.** It is the first item of "Next" in `NOW.md`, and Stage 6 puts it and this stage in their places there. Whatever it finds later is fixed in its own change, before `v0.5.0` is released.
- **Not looked at** in light, dark, a contrast theme or at 360 pixels, because nothing on the page changed.

**Checks:** format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 190 tests with Rust, the demo build, 26 tests with `node --test`, and the browser test in Chrome (11 pass, with Google's chromedriver 159). All pass. CI has not run yet.

---

# Stage 2 — Compare, as Pure Logic

```
Work out what changed between two readings, without the window. No Windows calls and no page yet.

1. A small form of a reading, "Before": for each file and folder, its record, sequence number, the
   record of its folder, its size and its bytes on the disk. Made from a Listing, as small as it can be,
   and without names. Put it with the other answers in crates/arrivals, or say why somewhere else is
   better.
2. Compare a Before with a new Listing: new, gone, grew and shrank, each with the bytes on the disk.
   A file that kept its size and only changed its date is not in it. Alternate streams count with
   their file, and a file with several names counts once, as everywhere else.
3. Matched by record and sequence number only. A rename or a move is no change. A record that was used
   again counts as gone and new.
4. What is gone is grouped by its folder in the new reading. If that folder is gone too, the nearest
   one that is still there, up to the top folder.
5. The largest of each, for lists: about 100, as the biggest files. And the totals.
6. Everything comes from the disk, so it must give errors, not panic, as the rest of crates/arrivals.
   A Before and a Listing of different sizes, or with nonsense in them, give an answer or an error,
   never a crash.

Verify: the full check set for both workspaces, and the WebAssembly build. New tests with made-up
disks from crates/made-up: a new file, a gone file, one that grew, one that shrank, a rename, a move, a
record used again, a file with two names, an alternate stream, a gone folder with files in it, and no
change at all. Measure the bytes for each file of a Before, and for C:'s 1.9 million records on paper.
```

## Stage 2 Report

**Done. `crates/arrivals` can keep a reading small, as a `Before`, and compare a new reading with it: new, gone, grew and shrank, each in bytes on the disk. No Windows calls and no page.**

**Where:** `crates/arrivals/src/compare.rs`, beside the other answers, because it is one of them and uses their `Sum`. The crate's first lines now name it as a third answer, kept apart from the two.

**A `Before`** (`Before::new(&listing)`)
- **24 bytes for each file and folder:** its reference (record and sequence number in one number, as on the disk), the reference of the folder its first name is in, and its bytes on the disk. A folder is told apart by a value in place of its bytes, which are always 0. No names and no dates.
- **Not its size, unlike the plan.** Every answer counts bytes on the disk, as everywhere else, so the size of the contents would only take 8 more bytes for each file. Without it, a `Before` is 24 bytes instead of about 32.
- It also keeps the numbers of the records that could not be read, so that what is in them later is neither new nor gone.
- Its memory is reserved exactly, and `memory()` says how much it is, for Stage 3.

**Measured:** a test checks 24 bytes for each file and folder, exactly. **On paper for C:,** 1.9 million records make 45.6 MB, where the whole list takes about 450 MB. While it compares, it needs 1 byte more for each record, and some for each folder that is still there (about 10 MB if C: has 300,000 folders), and 16 bytes for each change.

**The comparison** (`compare(&before, &listing)`)
- **Matched by record and sequence number only.** A rename or a move is no change. A record that NTFS used again has a new sequence number, so its file is gone and the new one is new, even with the same name and size.
- **Only the bytes on the disk count.** A file with a new date or new contents but the same size on the disk is not in it. Alternate streams are in the bytes of their file. A file with several names is one entry, so it counts once. Folders are never in it.
- **What is gone is grouped by its folder in the new reading,** even if that folder was renamed or moved. If the folder is gone too, the nearest one above it that is still there, up to the top folder. Each folder is looked up once, and then remembered.
- **New, grew and shrank hold every change, largest first,** and the totals. Not only about 100, unlike the plan: the map of Stage 3 needs all of them, as `Arrived::files` holds all files. The lists take the first 100, as the biggest files do.
- **No answer is added to another.** The type's own text says that what is gone did not make room for what is new.

**Nothing on the disk can make it panic.** It has the same rules as the rest of `crates/arrivals`, which forbid panics in its code. There is no error to give: every pair of readings gives an answer, and a damaged or unrelated pair gives a strange answer. It counts what makes no sense in `unknown`: records that could not be read in either reading, and record numbers too large for a disk. Folders inside each other end after at most as many steps as there are folders, and then go to the top folder.

**Tests:** 15 new ones, in `crates/arrivals/tests/compare.rs`. Most use made-up volumes from `crates/made-up`, built as bytes and read twice by the parser. So `crates/arrivals` gets `whatfilled-made-up` as a dev-dependency, with its row in `DEPENDENCIES.md`. They cover a new file, a gone file, one that grew, one that shrank, a new date alone, a rename, a move, a record used again, a file with two names (new, and gone from the folder of its first name), an alternate stream, a gone folder with files in it (up to the nearest folder that is left, and up to the top folder), every kind at once, and no change at all. Lists made by hand cover what a disk would never give: empty and unrelated readings, folders inside each other, a record twice, a folder that is a file now, a size as large as a number can be, a record number too large, and records that could not be read. Each test also checks that the totals match the lists, and that the lists are largest first.

**Checks:** format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, and 205 tests with Rust. All pass. Nothing on the page changed, so the demo and the browser test were not run again. CI has not run yet.

---

# Stage 3 — Read Again in the Window

```
Let the window read the same drive again and keep the first reading small while it does.

1. ui/app/src/reading.rs: "read again" makes a Before from the Session, drops the Session, then reads
   as now. There is never memory for two lists, only for one list and one Before. A comment says so, in
   place of the one about memory for two.
2. The Before is dropped when another drive is read, on "Back to the start", when the window closes,
   and if the second reading fails or is cancelled. Then the next reading is a first one again.
3. Only the same drive: the volume's serial number. The parser and the helper don't have it yet. Find
   the smallest way: from the boot sector the helper already reads, or from Windows without admin
   rights, beside the free space. The helper's messages change only if there is no other way, and the
   report says why.
4. ui/bridge: Session gets the Before from outside, or nothing, and a new question `compare` gives the
   totals, the lists and, for each block of the map, how much is new or grew. `drive` says whether there
   is something to compare with, and when the first reading was.
5. The demo: a second made-up disk, the first one with changes in it, worked out from the first and not
   written down twice. "Read again" in the demo reads that one.
6. Measure on the made-up disk, and on paper for C:: the most memory during a second reading, beside
   a first one.

Verify: the full check set for both workspaces, the WebAssembly build, the demo build, and node --test.
New tests: read again, read another drive (the Before is gone), cancel the second reading (the Before is
gone), and a different serial number behind the same letter. Report that the helper program did not
change, or exactly what did and why.
```

## Stage 3 Report

**Done. The window and the demo can read the same drive again and compare. The page doesn't ask for it yet: that is Stage 4.**

**The window** (`ui/app/src/reading.rs`)
- **A new command, `again`,** reads the drive of the last reading again. `read` stays a first reading. In the thread that reads, the last `Session` makes a `Before` and is dropped, and then the drive is read as before. The comment now says: there is never memory for two lists, only for one list and one small first reading.
- **The `Before` is gone** when this thread ends, whatever happens. So it is gone if the second reading fails or is cancelled, and the next reading is a first one. It is also gone when another drive is read, on "Back to the start" (`forget` drops the session it would come from), and when the window closes.
- **`again` is allowed for the page** in `build.rs` and `capabilities/main.json`, beside the other commands.

**Only the same drive: Windows' serial number,** from `GetVolumeInformationW`, which needs no admin rights. It is the new `serial` in `crates/helper/src/windows.rs`, beside `space`, and is asked at the same moment as the free space, after each reading. If the serial number is not the same, or Windows doesn't know it, the second reading is a first one. A test checks it against what `vol C:` shows.

**The helper program did not change.** Only its library has the new function, and only the window calls it. `main.rs` and `message.rs` are the same, and no message changed. The program has the same size as before, 331,776 bytes. Its hash is not the same, but it changes with every build, also without any change to the code.

**The bridge** (`ui/bridge`)
- **`Session::new` gets an `Earlier` from outside, or nothing.** An `Earlier` is a `Before`, with the time and the free space of the first reading. `Session::keep` makes one. The comparison is made at once, during "preparing", and then the `Before` is dropped.
- **A new question, `compare`:** when the first reading was, the free space then and now, and for new, grew, shrank and gone the totals and the first 100 of each, largest first, as the biggest files. Gone is by folder. With the number of the last map, it also says how much is new or grew in each block, as `light` does for what arrived. Without a first reading, it is an error.
- **`drive` says `since`:** when the first reading was, or `null`.
- `crates/view` can now add up any bytes of any files for the blocks of a map. Arrived and the kinds use the same code.

**The demo**
- **A second made-up disk,** `disk_later` in `crates/made-up`. It is the same story, built with a flag, so nothing is written twice. In the meantime the game downloaded a patch and more videos were copied from the phone (8 new files), the virtual disk grew by 6.4 GB, the mail archive shrank by 754 MB, the app deleted its oldest version with its folder (16 files), and 10 downloads were deleted. The new files get the last records, so that every other file keeps its own. A test in `crates/made-up` checks every change. A third reading finds nothing.
- **`Demo::again`** reads that disk and compares, after it has dropped the first list, as the window does. The JavaScript doesn't call it yet.
- `questions.json` can now say `{"again": now}`, so that both the browser and Rust test the answers after reading again. The answers for the first disk did not change, except for `"since":null`.
- The WebAssembly grew from 138 KB to 153 KB as a download.

**Measured**
- **A `Before` of 2 million records** (the made-up drive of `ui/bridge/examples/speed.rs`, which now measures this too) takes **48.0 MB**, and 48 ms to make. A session with the comparison took 689 ms, and one without took 738 ms. That is one run of each, so the comparison takes less time than the difference between two runs. The answer to `compare` took 1 ms.
- **The made-up disk:** about 4,400 records, so a `Before` of about 105 KB.
- **On paper, for C::** a first reading needed up to about 950 MB of memory for all parts together (`NOW.md`). A second one needs that, plus the `Before` of 46 MB for 1.9 million records: about 5% more. Stage 5 measures it.

**Tests:** 9 new ones. In the window: read again and compare (and a third time), another drive (the `Before` is gone, also after "Back to the start"), a cancelled and a failed second reading (the `Before` is gone), and another serial number behind the same letter, or none. In the bridge: `compare` with every kind, by block of the map, nothing changed, and nothing to compare with. In `crates/helper`: the serial number. In `crates/made-up`: the second disk. In the demo: reading again, with the same answers in the browser and in Rust.

**Checks:** format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 214 tests with Rust, the demo build, and 26 tests with `node --test`. All pass. The page didn't change, so the browser test was not run. The window was compiled and its tests ran, but it was not opened. CI has not run yet.

---

# Stage 4 — Show the Comparison

```
Show what changed since the first reading, on the page and in "Copy as text". Follow docs/design.md.

1. "Read again" near the answer, only after a drive was read. It says what it does in a few words:
   that it compares with this reading, and keeps nothing.
2. After the second reading: one large line, such as "Since 14:02: 6.4 GB new or grown, 2.1 GB gone",
   and Windows' free space before and after under it. Not one net number: new and gone are not added
   up, just as "arrived" and "may have grown" are not.
3. A list, as the others: largest first, "New", "Grew", "Shrank" and "Gone", where gone is by folder.
   Rows can be clicked, as in V7, except for what is gone, which has no place on the map.
4. The map lights what is new or grew, in the same way as arrived. Decide what happens to the slider
   and the two answers while the comparison is shown: they stay, they move below it, or there are two
   views as "Folders" and "Files". They must never look as if they could be added to it.
5. "Copy as text": a short block for the comparison, after the two answers. The longest report must
   still fit on 30 lines. The command doesn't change, and crates/cli/tests/report.txt keeps both sides
   the same for the rest.
6. No change at all says so: "Nothing changed since 14:02." A failed second reading keeps nothing, and
   says that the next one is a first reading.
7. Look at it in light, dark, a contrast theme and at 360 pixels, with a screen reader's names checked
   in the page's tests.

Verify: the full check set for both workspaces, the demo build, node --test for
ui/demo/tests/demo.test.mjs and ui/page-tests/*.test.mjs, and the browser test in Chrome. New tests: a
comparison with changes of every kind, with none, after a failed second reading, the copied text with
and without a comparison, and at most 30 lines in the longest report.
```

## Stage 4 Report

**Done. "Read again" is under the answer, in the window and in the demo. After it, the page shows what changed since the first reading, as its own view.**

**The button.** "Read again", with "Compares with this reading. Nothing is saved." beside it, which is also its description for a screen reader. It is there after every reading, also after a second one. In the window it starts the admin prompt and the progress screen, which now says "Reading C: again, to compare". The window's own button in the header was "Read again, or another drive", and is "Back to the start" now, so that there are no two buttons that read again. In the demo, it reads the second made-up disk, and then a third reading finds nothing.

**The decision about the slider and the two answers: two views.** After a second reading, two pressed buttons stand above the answer, as "Folders" and "Files" do: "What changed since 14:02", which is shown first, and "What arrived, by date", which is the page as before. In the first view, the slider, the lengths of the period, the two answers and the key for "may have grown" are not on the page at all. So the comparison is never beside them, and nothing can look as if it could be added to it. Both views share the map and its details.

**What changed**
- **One large line:** "Since 14:02: 12.7 GB new or grown, 1.8 GB gone". New and grown are together, and gone is never subtracted. A time on another day has its date.
- **Under it,** the free space now and how it changed: "C: has 89.4 GB free of 500.0 GB, 10.1 GB less than at 14:02." The files and the free space are not compared.
- **Then what shrank,** in a line of its own, such as "Separately, 1 file shrank by 754 MB in all.", as "may have grown" has its own line beside what arrived.
- **No change at all:** "Nothing changed since 14:02." If only something shrank: "Since 14:02: nothing new, grown or gone".
- **Four lists,** New, Grew, Shrank and Gone, largest first, in the same rows as the others: 8 rows and "Show more", up to 100, and a line for the rest. Grew and Shrank say how large the file is now. Gone is by folder, with how many files, and its rows are text, not buttons, with a line that says why. The other rows lead to the map, with "Back to the list", as in V7. Files in records that could not be read get a line, if there are any.
- **The map** lights what is new or grew with the same orange fill as what arrived, and says "new or grown" where it says "arrived". The key says "New or grown since 14:02". The details say "It is new since 14:02.", "It grew by 6.4 GB since 14:02." for a file, and how much is new or grown for a folder.
- **A screen reader** hears the large line and what shrank after a second reading, and after a change of view. The focus is on the pressed view then.

**A failed second reading** keeps nothing, and the window says so after its reason: "Nothing was kept of the first reading, so the next one is a first reading again." A cancelled second reading says that too, and no longer goes back to the start without a word, because the first reading is gone as well.

**"Copy as text"**
- **One line after the two answers,** such as "CHANGED SINCE 14:02: 12.7 GB new or grown, 1.8 GB gone, 754 MB less in files that shrank", or "CHANGED SINCE 14:02: nothing". The free space line gets how it changed: "89.4 GB free of 500.0 GB, 10.1 GB less than at 14:02". Nothing else changes, so `crates/cli/tests/report.txt` still keeps both sides the same, and the command did not change.
- **Why only one line:** the longest text for a period until now had 29 lines, and the stage allows 30. With the comparison, it has exactly 30, and a test checks both.
- **Not fixed: a period with an end.** On the page, such a text has 2 more lines than the command's, about the last change of a file. Its longest had 31 lines before this stage, and has 32 with a comparison. The command has no such periods, so its 29 lines are still true.

**`docs/design.md`** has the two views, what the orange means in each, and that gone is listed by folder and can't be clicked.

**Looked at** in Chrome without a window, on the demo: after a second reading, after a third with no change, and the first page with the new button. In light, dark, a contrast theme of Windows and with more contrast, at 1100 and at 360 pixels. At 360 the views and the button wrap, and long paths go on in the next line.

**Tests:** 5 new ones. In the browser: reading again in the demo, with every kind of change, both views, the rows and the way back, the names and the description that a screen reader gets, the copied text, and a third reading with no change. For the copied text: with and without a comparison, nothing changed, a date on another day, and at most 30 lines in the longest text. For the words: what changed, the time of the first reading, and the free space. In the window: that the progress screen knows it reads again, and what a failed or cancelled second reading says.

**Not tested in a browser: a failed second reading.** The demo's disk can't fail, so this is only tested in the window's own tests. The window was compiled and its tests ran, but it was not opened: that is Stage 5.

**Checks:** format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 215 tests with Rust, the demo build, 29 tests with `node --test` for the demo and the page, and the browser test in Chrome, with 12 that pass. All pass. CI has not run yet.

---

# Stage 5 — Compare on a Real Drive

```
Charlie reads C:, changes some files on purpose, and reads again. Nothing from the drive goes into a
report: no names and no copied text, only counts, sizes, times and what Charlie says.

1. Build the release programs and start the window. Charlie accepts the prompt for the first reading.
2. Between the readings, make changes whose sizes are known, in a folder of Charlie's own: a new file
   of 2 GB, a file that grows by 500 MB, a file that is deleted, and a file that is renamed and moved.
   Use only files that were made for this test. Delete them at the end.
3. Read again. Is every change there, with the right size, and is the rename no change? What else
   changed on C: in those minutes, and does it make sense?
4. Windows' free space before and after, beside the files.
5. Read again a third time, right away. How much changes on C: when nobody does anything?
6. Measure as in Stage 3 of V9, and compare: from the click to the answer, for a first and a second
   reading, the most memory of everything together during each, and the time of `compare`.
7. Ask Charlie one question at the end: would this have told them what filled the drive, if they had
   read it before the 40 GB went missing?

Verify: the full check set. Report the numbers, every change that was made and whether it was found, and
what Charlie said.
```

## Stage 5 Report

**Done. Charlie accepted five admin prompts. The second reading found all four changes to the byte, and the rename and move was no change. The files and Windows' free space agree within about 1 MB. No program code was changed.**

**How:** the release programs from `scripts/package.ps1`, in a temporary folder. A script pressed the buttons through WebView2's debugging port, which is switched on by an environment variable for the test only, and read the answers from there. Another sampled the memory of the window, its WebView2 processes and the helper about every 0.2 s. Both print numbers only, and match paths only against the test folder.

**The changes,** in a folder made for this test in Charlie's own files, and deleted at the end. Sizes in MB as Windows counts them (1 MB is 1,048,576 bytes).

| Change | Made | Found |
|---|---|---|
| A new file | 2,048 MB | New, 2,048.0 MB |
| A file that grew | 100 MB, then 600 MB | Grew by 500.0 MB, "now 600.0 MB" |
| A deleted file | 300 MB | Gone, 1 file of 300.0 MB, by the test folder |
| A file renamed and moved to another folder | 200 MB | In none of the lists, and not gone |

The changes took 43 s. The moments of the two readings were 1 min 35 s apart. The large line said "Since 15:47: 2.5 GB new or grown, 751 MB gone".

**What else changed in those minutes,** and it makes sense: 42 more new files of 9 MB in all, mostly temporary files of programs and Chrome's browsing data. 15 more files grew by 4 MB, and 1 file in Windows' folder shrank by 4 KB. Besides the test file, 971 files of 451 MB are gone. 957 files of 449 MB were in one folder of Charlie's own files, outside this repo, probably a build of another project. The rest are temporary files, Chrome's data, and the files of the Claude session that ran this test. No file was in a record that could not be read.

**Windows' free space,** beside the files: 31.9 GB free before and 30.1 GB after, of 459.9 GB, so 1,899,638,784 bytes less. The files add up to 2.501 GB new or grown, minus 0.733 GB gone, which is 1.768 GB. That agrees within the rounding of these numbers, about 1 MB. The page said "1.8 GB less than at 15:47", and never puts the two side by side.

**A third reading, with nobody doing anything,** a few minutes later. The prompt waited about a minute for Charlie. The large line said "Since 15:49: 11 MB new or grown, 992 KB gone". That was 30 new files of 6 MB and 14 that grew by 5 MB: temporary files (also this test's own scripts), Chrome's data, files in Windows' folders and in ProgramData, and 0.5 MB more of NTFS's own files. 3 files shrank by 336 KB in all, and 36 files of 1 MB are gone. The free space was 4.0 MB less, while the files were about 10 MB more. `LIMITS.md` says why these differ.

**Measured,** beside Stage 3 of V9

| | V9 | First reading | Second | Third |
|---|---|---|---|---|
| From the click to the answer, with the prompt | 29 s | 45.8 s | 39.2 s | 87.5 s |
| The prompt was answered after | | 7.5 s | 7.8 s | 61.3 s |
| From the answer to the prompt until the answer | | 38.3 s | 31.4 s | 26.2 s |
| Of that, reading the index | | 33.9 s | 28.7 s | 24.7 s |
| Most memory, everything together | 924 MB private, 1,084 MB working sets | 918 MB private, 1,109 MB working sets | 980 MB private, 1,184 MB working sets | 987 MB private, 1,175 MB working sets |
| Most of each | helper 463, window 570, WebView2 288 MB | helper 470, window 547, WebView2 204 MB | helper 469, window 547, WebView2 201 MB | helper 469, window 555, WebView2 202 MB |
| The window stopped responding | never, in 304 samples | never, in 245 | never, in 282 | never, in 646 |

- **A second reading needs 62 to 69 MB more** of everything together than the first one. Stage 3 worked out 46 MB on paper for the first reading kept small. The window's own most was the same, because the first list is gone before the helper sends the second one.
- **Reading took longer than in V9** the first time, and less each time after. This log changed nothing in the parser or the helper's reading, so it is probably the drive's cache and what else the PC was doing.
- **The comparison** is made while the window says "Sorting it". That step and showing the page took 1.6 s after the first reading, 1.0 s after the second and 0.6 s after the third. So comparing did not make it slower that can be seen. **The answer to `compare`**, asked 7 times from the page, took a median of 10.3 ms right after the second reading and 4.5 ms later, with the debugging port in between. Stage 3 measured 1 ms in Rust.

**What Charlie said:** asked whether this would have told them what filled the drive, if they had read it before the 40 GB went missing: **"Yes."**

**Found: a window that didn't end.** After the third reading, the test script closed the window with `taskkill` and then `CloseMainWindow`. The page and WebView2 were gone, but the program went on, idle and with 495 MB, and its WebView2 folder stayed in the temporary files. It was ended by force. To find out whether a person can run into it, Charlie accepted two more prompts. A window without the debugging port read C:, read again, and was closed with its X, as a person does. It ended at once with code 0, and its folder was gone. `taskkill` alone closes a new window too, with and without the debugging port. So it came from that order of closing after readings, which nobody does by hand. It was not looked into further.

**Verify:** format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 215 tests with Rust, the demo build, 29 tests with `node --test` for the demo and the page, and the browser test in Chrome with 12 that pass, with Google's chromedriver 159. All pass. CI and fuzzing are green for Stage 4 (`0807f4c`). Only this log changed. The fix of the number of new tests in the report of Stage 4, from 9 to 5, is in this commit too: Rust went from 214 to 215 tests, `node --test` from 26 to 29, and the browser test from 11 to 12.

---

# Stage 6 — Coherence + Verify

```
Check that the programs, the demo, the documents and the claims agree. No release in this log: v0.5.0
is released in V11, with the installer.

1. Run the full check set for both workspaces from a fresh clone.
2. README.md: "Read again" in a few words, and the memory, if Stage 5 changed it. Say that both
   readings are in memory only.
3. LIMITS.md: what a comparison can't see. A file that came and went between two readings. Changes
   during a reading. A drive with a new serial number. Files and free space that don't match. Read all
   of LIMITS.md against what the app does now.
4. PLAN.md: the "Won't do" entry for saved scans still holds, and says why comparing in memory is
   different, as decided on 2026-12-20. Change it only if the words no longer fit.
5. Make the two pictures of the demo again if the page changed where they show it, and their
   descriptions.
6. NOW.md: V10 is done, the comparison is in the list of what works, with what is open. The second
   person's test and Stage 1 in their places.

Verify: the full check set; CI and fuzzing green on the last commit; the demo build has the comparison.
Report anything that was skipped and why.
```

## Stage 6 Report

**Done. The documents say what the window does now, and the demo's pictures show "Read again". One thing that Stage 4 broke on the page is fixed: the key of "may have grown" had lost its stripes. `NOW.md` says that V10 is done. Nothing is merged or released: `v0.5.0` is released in V11.**

**1. From a fresh clone** of `updatelog/v10` at `stage5v10`, in a new folder: format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 185 and 30 tests with Rust, the demo build, 29 tests with `node --test`, and the browser test in Chrome with 12 that pass. All pass.

**Found while making the pictures: the key of "may have grown" was a thin blue line** instead of a striped square, in the window and in the demo, since Stage 4. To hide the key in the comparison view, Stage 4 put it into a `span` of its own, and in there the square had no size. That `span` is now laid out like the key beside it, in `ui/page/page.css`. Looked at in light, dark, with forced colours and at 360 pixels: a square of 16 pixels each time. Stage 4's look at the page missed it.

**2. README.md:** "Read again" as a point of its own, after "may have grown": what it shows, to the byte, and that a file that was only renamed or moved is no change. The memory, from Stage 5: about 1 GB when the drive is read again. Under "Promises": the first reading is kept in memory, small and without names, and both are gone when the window closes. "Won't do" still has saved scans.

**3. LIMITS.md** has six new points for the comparison:
- It sees two moments only: a file that came and went between them, one that grew and shrank back, and new contents of the same size are not in it.
- Changes during a reading may be in it or not, with the 11 MB that Stage 5's third reading found.
- Saving by replacing is gone and new, also with the same name and size.
- What is gone has no name, so it is shown by its folder.
- Only the same drive, by its serial number. After formatting, the second reading is a first one.
- Files and free space don't match exactly, with Stage 5's numbers.

Three old points were no longer quite true, and changed: deleted files show as "gone" between two readings, "Read again" measures growth, and the free space is asked again when the drive is read again. The rest was read against the app and still holds.

**4. PLAN.md** did not change. Its entry for saved scans already says why comparing in memory is something else, as decided on 2026-12-20, and its build order has `v0.5.0` with read again, an installer and winget.

**5. The two pictures** are new, because "Read again" now stands under the answer, where they show the page. They are 46 pixels higher than before, 1200 × 902, so that the dates of the timeline are still in them. They were made from the demo in Chrome without a window, as before. Their descriptions in `README.md` and in the demo's `fallback.html` name the button, and `fallback.html` has the new height.

**6. NOW.md:** V10 is in the table as done. "New for v0.5.0, not released yet" says what read again does, how it keeps nothing, and what Stage 5 found on C:. The window's memory has the second reading.
- **The second person's test** is still owed. It stays first under "Next", now before `v0.5.0` is released, and "Open" says that V10's Stage 1 changed nothing because of it.
- **Also open now:** using the comparison by hand on a real drive, the window that kept running after `taskkill` in Stage 5, and the 32 lines of copied text for a period with an end, from Stage 4.
- **"Next"** has V11 for the installer and the release.

**Verify:** after the fix, again in this folder: the demo build, 29 tests with `node --test`, and the browser test in Chrome with 12 that pass. The demo build has "Read again" and the second disk. CI and fuzzing are green for Stage 5 (`408eb86`). **Skipped:** nothing of this stage. A real screen reader, a phone and Safari were not tried, as in every log before. The merge waits for Charlie.

---

# After These Stages
- The window can measure what grew, instead of only guessing that it may have. It is the answer for those who open WhatFilled before the drive fills, and for "what does this update really leave behind?".
- **Next is V11, v0.5.0 2/2:** an installer with an entry in the Start menu, the release of v0.5.0, and then the winget request on Charlie's word. The kind of installer is decided there, before the first one is published, because changing it later can stop updates.
- Still deferred: SignPath until people use it, the USN journal and the backup checker (see `PLAN.md`). Not planned: saved scans, or a comparison after the window was closed.
