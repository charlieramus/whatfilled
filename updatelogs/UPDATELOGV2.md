charlie

# WhatFilled — v1 2/3: Command Line and First Release
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` first, then `PLAN.md`. V1 built `crates/ntfs`: bytes of an NTFS volume in, a `Listing` of files with sizes, paths and dates out. It matches Windows exactly on one small test volume, but **it has never read a real drive**, and nobody can use it yet. This log is 2 of the v1 set (V1 parser → V2 command line and first release → V3 window, live demo and launch).

**Arrived = files that appeared on the drive in the period. May have grown = large files that were there before and changed in the period.**

This log builds only the `whatfilled` command, the helper that reads the drive as admin, and the first release. It does **not** build a window, a treemap, a time slider, the browser demo or a winget package, which are V3.

## Decisions
Proposed by Claude, approved by Charlie on 2026-12-19.

- **Riskiest first:** Stages 1 and 2 read a real drive and grade the result before anything is built on top. If the parser is wrong or too heavy there, fix that first.
- **Two programs, one download:** `whatfilled.exe` runs as a normal user. `whatfilled-helper.exe` asks for admin, reads, answers and exits. Two files make it easy to see exactly what runs as admin.
- **What the helper sends:** names, sizes and dates, **never file contents or raw bytes of the drive**. The MFT holds the contents of very small files, including other people's, so passing on raw bytes would let a normal user read files they are not allowed to open. The cost is that the parser runs as admin. That is acceptable because it has no unsafe code, no dependencies, and is fuzzed.
- **How it sends them:** through a named pipe, because a program started with the admin prompt can't hand back its output directly. No temporary files, no network.
- **"Arrived" date:** the later of the two creation dates NTFS stores. Unzip tools and installers usually set the first one back, while the second keeps the real date. Stage 4 checked this rule against real files, and it holds.
- **Hard links:** a file with several names counts once, with the latest date among its names. A later link adds no data. (Changed in Stage 4. It was the earliest name, but a later link copies the file's own date, which can be set back. So the earliest can be wrong, and the latest is never later than the real one.)
- **Sizes:** the report uses size on disk, because the question is what filled the drive.
- **"May have grown":** at least 100 MB on disk, arrived before the period, modified in it. Shown as a list of files with their full size and **no total**, because a total would look like an amount of growth.
- **Small command:** a drive and `--since`, plus `--help` and `--version`. No config file, no colours, no JSON, no `--until`.
- **Dependencies:** `windows-sys` for the few Windows calls that Rust's standard library lacks (the admin prompt, the pipe, local time). Arguments are read by hand. The parser stays at zero.
- **Unsafe code:** only in the code that makes those Windows calls. The helper program and the report logic forbid it, as the parser does.
- **Privacy:** nothing read from a real drive is committed or pasted into a report. That includes file and folder names. Reports hold counts, sizes and times only.
- **Release:** unsigned, 64-bit Intel/AMD Windows only, with checksums and build attestations.
- Between a medium feature and a large one: seven stages.

---

## Before Stage 1 (Charlie, once)
- Done on 2026-12-19: the decisions above are reviewed, V1 is merged, and `updatelog/v2` is created from `main`.
- Install WinDirStat, for the comparison in Stage 2: `winget install WinDirStat.WinDirStat`
- **Before Stage 6, decide whether the repo can be public.** It is private now. GitHub only offers build attestations for private repos on its Enterprise Cloud plan, and nobody else can download a release from a private repo. Making it public also shows the whole history, including the name and email address on every commit.

Stages 1, 2, 3, 4 and 7 need Charlie to accept an admin prompt or run a command in an admin terminal.

---

# Stage 1 — Read a Real Drive

```
Find out what happens when the parser meets a real drive. Nothing else in this log is safe to
build until this works.

1. Create crates/helper (package whatfilled-helper) with a reader that implements
   whatfilled_ntfs::ReadAt for a live volume such as \\.\C:, opened for reading only.
   - Windows only reads whole sectors from a raw volume, and the parser asks for any range.
     Round each read out to the drive's sector size and hand back only the part asked for.
   - A read past the end must return UnexpectedEof. Volume::open depends on it. Find out what
     Windows really returns there, and do not guess.
   - Try the standard library first. Add a dependency only if it cannot do this.
2. Test the rounding without admin, against a fake volume that refuses unaligned reads: reads
   inside one sector, across sectors, at the very end and past it, with 512 and 4096 bytes.
3. Add an example, `probe <drive>`, that prints numbers only and never a name: sector, cluster
   and record size; pieces of the MFT; files and folders; unreadable records grouped by
   reason; total on disk; time; and most memory used.
4. Charlie runs the probe on C: in an admin terminal, three times.
5. Fix what it uncovers. Each parser fix gets a test with made-up bytes, never a copy of data
   from the drive.
6. Add the CI result of commit f1b569e to the Stage 7 Report in UPDATELOGV1.md.

Verify: cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test; the wasm32
build of the parser; cargo deny check; CI green. Report the probe's numbers, every unreadable
record by reason, and what was fixed.
```

## Stage 1 Report

**Done by Claude. Charlie accepted the admin prompts.** The parser read Charlie's C: drive without a single unreadable record, so no parser code changed. It is too heavy, though: see Stage 2.

**1. The reader** is `SectorReader` in the new `crates/helper` (package `whatfilled-helper`). It opens `\\.\C:` with `File::open`, which asks for read access only, takes the sector size from the boot sector, rounds every read out to whole sectors, and hands back only the part asked for. The standard library was enough, so the only dependency is our parser. There is no unsafe code, and the same lints against panics as in the parser.

**2. What Windows really does** on a live volume:

| Read | Windows answers | The reader answers |
|---|---|---|
| Start or length is not a whole sector | Error 87 | The right bytes |
| The last sector of the last whole cluster | All of it | The right bytes |
| Crosses the end | Only the part before the end, no error | `UnexpectedEof` |
| Starts at or after the end, however far | 0 bytes, no error | `UnexpectedEof` |

The end is not where the boot sector says. Windows stops at the last **whole cluster**: 7 sectors before the count in the boot sector. The first version of the probe assumed the boot sector was right, so its reads "across the end" were all past it. It now looks for the real end. This does not affect the parser, because the MFT is made of whole clusters.

**3. Tests without admin:** 5, in `crates/helper/tests/sectors.rs`, against a fake volume that refuses what Windows refuses, with 512 and 4096-byte sectors. They cover reads inside a sector, across sectors, at the very end and past it, a source that returns less than asked for, and a hand-built volume whose list is the same with and without the reader.

**4. The probe on C:** (release build, Core i7-1165G7). Charlie asked Claude to run it, so it ran through the admin prompt and not in a terminal. Three runs in a row, then one with the corrected probe, which also measures reading.

| | Run 1 | Run 2 | Run 3 | Run 4 |
|---|---|---|---|---|
| Files | 1,480,055 | 1,480,056 | 1,480,049 | 1,480,063 |
| Folders | 369,237 | 369,237 | 369,237 | 369,238 |
| Total on disk (GB) | 429.336 | 429.336 | 429.337 | 429.336 |
| Unreadable records | 0 | 0 | 0 | 0 |
| In an unknown location | 0 | 0 | 0 | 0 |
| Time to open | 779 ms | 59 ms | 77 ms | 114 ms |
| Time to list | 25.6 s | 25.3 s | 26.0 s | 23.1 s, of which 18.4 s reading |
| Most memory | 1290 MB | 1290 MB | 1290 MB | 1290 MB |
| Memory of the finished list | 609 MB | 609 MB | 609 MB | 609 MB |

Sectors are 512 bytes, clusters 4096 and records 1024. The MFT is 1.98 GB in 8 pieces, with 1,937,152 records. 89,506 files have several names. The numbers of files differ a little because the drive was in use.

**5. What it uncovered:**
- **Memory.** The peak is 697 bytes per file, close to the 770 that V1 predicted, but this drive has 1.85 million files and folders. 1290 MB is far above the 500 MB limit, so Stage 2 has to reduce it.
- **Time.** Most of it is reading the MFT, not parsing it.

**6. The CI result of `f1b569e`** is in the Stage 7 Report of `UPDATELOGV1.md`: every job was green.

**Also changed:** CI runs clippy on Windows now, and the Ubuntu tests leave the helper out, because it only builds for Windows. `probe` also accepts an image file, so it can be tried without admin.

**Verify (local):** format, clippy, the wasm32 build, `cargo deny check` and all 74 tests pass. The CI result of this commit is added with Stage 2.

---

# Stage 2 — Right and Light on a Real Drive

```
The list now comes from a real drive. Show that it is right, and that it fits in memory.

1. Extend the probe with a comparison against Windows itself: walk the folders that an admin
   can open, and compare path, size and both normal dates with the listing. Print counts
   only: matched, only in the listing, only in Windows, different by field. Files change
   while this runs, so separate "changed during the scan" from a real difference.
2. Compare the total on disk with WinDirStat (run as admin) and with the used space Windows
   reports. The target from PLAN.md is within 1% of WinDirStat. Explain any larger
   difference by its cause, such as hard links, alternate data streams, compressed system
   files, or folders. Do not adjust numbers to make them fit.
3. Use the memory measured in Stage 1. If the peak is above 500 MB on Charlie's drive, reduce
   it, starting with whatever takes the most. If it is below, change nothing and record it.
4. Try a volume with 4096-byte sectors, on a virtual disk. If Windows Home cannot make one,
   say in LIMITS.md that it is not tested.

Verify: the full check set; the V1 accuracy test still matches exactly; the comparison with
Windows has no unexplained difference; the WinDirStat numbers are in the report. Report
memory and time before and after any change.
```

## Stage 2 Report

**Done by Claude. Charlie accepted the admin prompts.** The list is right and fits in memory. One thing is observed but not fully understood: why Windows writes the dates of some open files so late (part 1).

**1. Compared with Windows itself.** `probe C: compare` walks the drive and compares path, size and both normal dates. Then it makes Windows write its cache to the disk, lists the drive again, and looks up everything that differed. The last of three full runs:

| | Names |
|---|---|
| The same | 1,998,295 |
| The same once the file itself is opened | 13 |
| The same once Windows wrote its cache | 3 |
| Changed during the scan | 80 |
| Windows has a newer date, and a program has the file open | 38 |
| Windows has a newer date and another size, and refuses to say whether the file is open | 1 |
| Only in the listing, or only in Windows | 0 |

- **The 38:** in the run before, 22 files of this kind could be looked up, and nearly all were logs, databases and trace files of programs. The disk still has the older date after Windows wrote its cache, so the listing shows what is on the disk.
- **The 1** is almost certainly a protected database of a running program. It was found by its size and by being alone in its folder, because Windows does not let even an admin open it. Its size matched in a later run, and its date kept moving.
- **Not understood:** five files of our own, kept open and written in different ways, had their new date on the disk by the time they were listed. So a file being open is not the whole cause. The delay was not reproduced.
- The 13 differ only from the copy of sizes and dates that a folder keeps, which Windows updates late.

For "arrived" this should not matter: in the first run, which listed the fields of all 39 differences, no created date differed. "May have grown" can miss the latest change to a file that is open.

Not compared: 8 folders that even an admin can't open (281 names, 6.87 GB), and NTFS's own files.

**2. The total.**

| | Bytes |
|---|---|
| WinDirStat 2.9.3, as admin | 457,824,501,144 |
| WinDirStat, each file counted once | 428,532,244,352 |
| Ours, just after it | 428,853,993,472 |

WinDirStat counts every hard link as a file of its own, which adds 29.29 GB. With its own export reduced to one row per file, the difference is 0.08%. As shown on its screen the difference is 6.3%, so the 1% target is only met for the same way of counting.

Windows reported 429,697,826,816 bytes in use just before the first comparison, when ours was 428,607,967,232: 0.25% less. 881,561,600 bytes of that are the folders' own indexes, which are left out on purpose. The other 0.05% was not looked into.

**3. Memory.** Each file is now turned into its final, small form as soon as it is read, and the list has no unused room.

| | Stage 1 | Now |
|---|---|---|
| Most memory | 1290 MB | 365.5 MB |
| Memory of the finished list | 609 MB | 303.9 MB |
| Most memory per file or folder | 697 bytes | 197 bytes |
| Time to list | 23.1 to 26.0 s | 23.1 to 26.3 s |

A new test fails if a normal file adds more than 250 bytes.

**4. 4096-byte sectors.** Windows Home can make such a virtual disk through its own API. The parser refused 1024-byte records on it, because it expected a record to be at least one sector. That is fixed and has tests. Two 1 GB volumes, with 1024 and 4096-byte records and 3,079 files and folders each, have no differences from Windows.

**The CI result of Stage 1** (`4590349`): CI and fuzzing were green.

**Verify (local):** format, clippy, the wasm32 build, `cargo deny check` and all 75 tests pass, including the V1 accuracy test. The CI result of this commit is added with Stage 3.

---

# Stage 3 — The Admin Helper

```
Let a normal program get the list with one admin prompt. This is the only code that runs as
admin, so it must be short enough to read in one sitting.

1. In crates/helper, add the program whatfilled-helper: takes a drive letter and a pipe name,
   opens the volume for reading only, lists it, sends the listing and exits.
   - Refuse anything but one drive letter and a pipe name of our own form. Otherwise someone
     could have it write to a file as admin.
   - Open the pipe so that the other side cannot act with the helper's admin rights.
   - Forbid unsafe code in the program itself.
2. In the same crate's library, add the other side: create the pipe, start the helper with the
   Windows admin prompt, read the listing, return it. V3's window will use this too.
   - Random pipe name, one client, this computer only, and only this user and administrators
     may connect. Check that the program that connects is the one that was started.
   - It must work when a different admin account answers the prompt.
3. Keep the message format simple, with a version number. The reader does not trust it: limit
   every count before reserving memory, and turn anything malformed into an error.
4. Make each failure a clear error: prompt declined, helper missing, wrong version, not NTFS,
   no such drive, helper stopped halfway. None of them may hang.

Verify: the full check set; tests for the message format (round trip, cut short, oversized
counts) and for refused arguments; Charlie accepts the prompt once and declines it once.
Report the helper program's line count, and every Windows call it makes directly.
```

## Stage 3 Report

**Done by Claude. Charlie accepted and declined the admin prompts.** A normal program now gets the whole list of C: with one prompt.

**1. The helper program** (`crates/helper/src/main.rs`) has 63 lines without its tests, and forbids unsafe code. What it uses as admin is 101 lines for reading the drive, the writing half of the message format, and the parser.
- It takes one drive letter and the 32 random digits of a pipe name. It adds the rest of the name itself, so no argument can point it at a file.
- It makes no Windows call directly. Through Rust's standard library it opens two things: the drive, for reading only, and the pipe, for writing only. It opens the pipe as "anonymous", so the other side can't act with its rights.
- It opens the pipe before the drive. If nobody is listening, it never touches the drive.

**2. The other side** is `read_drive` in the same crate's library. All unsafe code is in `windows.rs`.
- The pipe has a random name, takes one program, refuses other computers, and only lets this user and administrators write to it. Creating it fails if the name is already taken.
- The process that connects must be the one that Windows started for us. Any other is refused.
- "No such drive", "network drive" and "not NTFS" are noticed before the prompt where Windows says so to a normal user.

**3. The message** starts with a version number, and `message.rs` describes every byte. The reader limits every count and text, and reserves memory only as data arrives. It also checks that no folder is inside itself, because a path would then never end. The reason for a damaged record is left out, since it can hold 4 bytes from the drive.

**4. Failures.** Each has its own error: prompt declined, helper missing, wrong version, not NTFS, no such drive, network drive, stopped halfway, no answer, a damaged message, and another program in place of the helper. Waiting has limits: 60 seconds for the helper to connect, and 20 minutes without any data. A very slow disk could need more than that.

**Added to the spec:** `.cargo/config.toml` builds the C runtime in, and makes Windows load DLLs from System32 only. Otherwise, a DLL left in the download folder could run as admin. The built helper has both: it imports 4 Windows DLLs, and the System32 flag is set.

**Tests:** 18 new ones with a purpose of their own, and one that only plays the misbehaving helper. They cover the round trip, a message cut short at every byte, every byte changed, oversized counts, refused arguments, and real pipes with helpers that stop, go silent, never connect or are from another version.

**On C:** (release build)

| | |
|---|---|
| Files and folders | 1,852,708 |
| Unreadable records | 0 |
| From the helper's start to the finished list | 30.1 s |
| Most memory of the helper | 385 MB |
| Windows of its own that appeared | 0 |
| Prompt declined | "the admin prompt was not accepted" |

**Not tested:** a prompt answered by a different admin account, because this account is an admin itself. The pipe allows all administrators for that reason. The memory of the receiving side was not measured, and is added with Stage 5.

**The CI result of Stage 2** (`8805db4`): CI and fuzzing were green.

**Verify (local):** format, clippy, the wasm32 build, `cargo deny check` and all tests pass. The CI result of this commit is added with Stage 4.

---

# Stage 4 — Arrived and May Have Grown

```
Turn a listing and a period into the two answers. Pure logic, with no Windows code, because
the V3 window and browser demo use it too.

1. Check the "arrived" rule first. Extend the probe to count, on a real drive, how often the
   two creation dates agree, which one is later, and by roughly how much. Then try the known
   cases with made-up files: copy, download, unzip with Explorer and with tar, move within
   the drive, move from another drive, rename, and a program that saves by replacing the
   file. Write down which date is right in each. If the rule in Decisions loses, change it,
   and say so there.
2. Create crates/arrivals (package whatfilled-arrivals): no dependencies except the parser,
   no unsafe code, and the same lints against panics. It must build for wasm32.
3. Return two separate results and never one number for both:
   - Arrived: the total, the files, and the folders that explain most of it. Go down into a
     folder while one thing inside it holds most of what arrived, so the answer is a useful
     folder and not "Users".
   - May have grown: the files, largest first, with full size and modified date.
4. Count each file once. Keep NTFS's own files and files in an unknown location in the
   totals, and label them. Report dates in the future and records that could not be read.
5. Update LIMITS.md with each case from step 1 where the date is wrong.

Verify: the full check set; tests for each rule, the edges of the period, hard links, empty
results and sizes near the maximum. Report the table of cases and the counts.
```

## Stage 4 Report

**Done by Claude. Charlie accepted the admin prompts.** The "arrived" rule holds, with one change for files that have several names.

**1. The rule, checked with made-up files.** `scripts/date-cases.ps1` makes them, and `probe C: dates <folder>` shows their dates. The "other drive" was a virtual disk. "Old" means a file whose own created date was set back to 2020 first, as an archive would.

| Case | Right date: in the file | Right date: in the name | Our answer |
|---|---|---|---|
| Copy, with Explorer or `copy` | yes | yes | right |
| Copy with `robocopy /COPY:DAT` | no | yes | right |
| Download, also under another name until it is done | yes | yes | right |
| Unzip with Explorer | no | yes | right |
| Unzip with `tar` or `Expand-Archive`, and a `.tar` with `tar` | yes | yes | right |
| Move from another drive with Explorer | no | yes | right |
| Move from another drive with `move` | yes | yes | right |
| Move within the drive, or rename | yes | yes | right |
| Rename the folder that an old file is in | no | yes | right |
| **Move or rename an old file** | no | no | **wrong: 2020** |
| Second name for a file | yes | yes | right |
| Second name for an old file | no | only in the first name | right, since the change |
| Save by replacing the file (`File.Replace`) | the old file's | the old file's | does not arrive |
| Save by deleting and making it again | the old file's | the old file's | does not arrive |
| Save by renaming a new file over it | yes | yes | arrives as a whole |

- Downloads were made with `curl` from a local file, not with a browser.
- In the two "does not arrive" cases, the file was there before, so "may have grown" is the better answer, and that is where a large one shows up. The modified date is right in both.
- **Changed:** a file with several names now has the date of its **latest** name. A new name copies the file's own date, which can be set back, so the earliest one can be wrong.

**2. The dates on C:** (1,482,718 files, 429 GB)

| The two dates | Files | GB |
|---|---|---|
| Agree within 2 seconds | 1,402,010 | 405.98 |
| The name's is later, by up to a day | 360 | 1.22 |
| ... by 1 to 30 days | 6,240 | 5.48 |
| ... by more than 30 days | 69,646 | 16.01 |
| The file's own is later, by up to a day | 3,504 | 0.48 |
| ... by more than a day | 958 | 0.16 |

For the last 7 days, the file's own date alone finds 50.40 GB. The rule finds 52.79 GB. No file has a date in the future or a date of zero. 6,053 files with several names have another date since the change, but only 4 of them in the last 30 days.

**3. `crates/arrivals`** has no dependencies but the parser, no unsafe code, and builds for wasm32 (CI checks it too).
- `arrived` returns the total, the files and the places. `may_have_grown` is a separate function and returns files only. No total exists there, so nothing can add it up by accident.
- **Places** start with everything directly on the drive. They go down into the one thing that holds more than half of a folder, as planned. **Added:** they also go down into any folder that holds a tenth of everything that arrived. Otherwise, five games next to each other would show as one folder called "common". The places always add up to the total, and a test checks that.
- Each place says when most of it arrived, without its first and last tenth.
- NTFS's own files and files in an unknown location are in the total, as places of their own. Dates in the future are counted apart.

**4. On C:**

| Period | Files arrived | GB | Places | May have grown |
|---|---|---|---|---|
| 24 hours | 132,180 | 20.33 | 33 | 10 |
| 7 days | 177,333 | 52.86 | 21 | 18 |
| 30 days | 248,272 | 74.20 | 22 | 16 |

It takes under 0.4 seconds. For 7 days, the 5 largest places explain 71%, and none of them is just "Users".

**5. `LIMITS.md`** now has the two cases where the date is wrong or means something else: an old file that was renamed or moved, and saving by replacing.

**The CI result of Stage 3** (`d2a0d1c`): CI and fuzzing were green.

**Verify (local):** format, clippy, the wasm32 build, `cargo deny check` and all tests pass, 13 of them new. The CI result of this commit is added with Stage 5.

---

# Stage 5 — The Command

```
Put it together: `whatfilled C: --since 7d`.

1. Create crates/cli, which builds whatfilled.exe. It accepts a drive (C or C:) and --since as
   days (7d), hours (24h) or a date (2026-12-01, from midnight local time). Without --since
   it uses 7d. Also --help and --version. A mistake gets one line that says what to type.
2. Before the admin prompt appears, say in one line why it is needed and that nothing will
   be changed.
3. Print a report that fits on one screen:
   - What arrived: total, then the main folders with size and date.
   - What may have grown: a separate section that says the growth can't be measured.
   - One line that says arrived is not the same as "the drive grew by this much".
   - Anything that makes the answer incomplete, such as records that could not be read.
4. File names come from the drive and can contain anything. Replace control characters, so
   that a name cannot change what the terminal shows.
5. Keep the wording plain. Errors say what happened and what to do next. Exit codes: 0 when it
   worked, 1 when it failed, 2 for a wrong command.

Verify: the full check set; tests for the arguments, the dates (including a change to or from
daylight saving time) and the report text; Charlie runs it on C: with 7d, 24h and a date, and
says whether the answer was useful. Report the time from accepting the prompt to the answer.
```

## Stage 5 Report

**Done by Claude. Charlie ran it on C: with 7d, 24h and a date, and found the answer useful as it is.**

**1. The command** is `crates/cli`, which builds `whatfilled.exe`. It accepts the drive as `C`, `C:` or `C:\`, and `--since` as `7d`, `24h` or `2026-12-01`. Both `--since 7d` and `--since=7d` work. Days are 24 hours each, and a date starts at midnight local time on that day's clock. There are no dependencies but our own crates, and no unsafe code. The calls for local time are in `windows.rs` with the others.

**2. Before the prompt** it says: "Windows will ask for admin rights, which reading the index of C: needs. Nothing will be changed." A second line says that a full drive can take a minute. Neither shows when it is clear that there is nothing to read, such as a drive that does not exist.

**3. The report** has at most 8 places and a line for the rest, then at most 5 files that may have grown and how many more there are. That makes 28 lines at most, and a new terminal window has 30. Very long paths still wrap.
- Sizes count as Windows does, so 1 GB is 1024 MB.
- Dates are the days when most of a place arrived. For periods of up to 2 days they have the time too.
- Under "arrived" it says that this is not how much the drive grew. Under "may have grown" it says that the growth can't be measured. There is no total there.
- Records that could not be read, and dates in the future, show under "NOT COMPLETE".

**4. Names** from the drive: control characters, line breaks and marks that turn the direction of text are replaced. The same goes for what the user types and for reasons that come from the helper.

**5. Errors** are one line that says what happened and what to do next. Exit codes are 0, 1 and 2 as planned. The report goes to the normal output and everything else to the error output, so `whatfilled C: > report.txt` holds only the report.

**On C:** (release build)

| | 7d | 24h | 2026-12-01 |
|---|---|---|---|
| From the helper's start to the answer | 31.0 s | 27.4 s | 43.5 s |
| Most memory, `whatfilled.exe` | 381 MB | 382 MB | 384 MB |
| Most memory, `whatfilled-helper.exe` | 404 MB | 404 MB | 404 MB |

- The third run was slower. The cause was not looked into.
- **Memory:** each program stays under 500 MB, but both have the list for a moment, so together they can need up to about 785 MB on this drive.

**Tests:** 16 new ones. They cover accepted and refused arguments, the days on which the clock changes (with New York's rules, whatever the computer's own zone is), the whole text of a report, its length, hostile names, and the exit codes of the real program.

**The CI result of Stage 4** (`7d37a81`): CI and fuzzing were green.

**Verify (local):** format, clippy, the wasm32 build, `cargo deny check` and all tests pass. The CI result of this commit is added with Stage 6.

---

# Stage 6 — Release Build

```
Make a release that a stranger can check. Do not publish it yet.

1. Add a GitHub Actions workflow that runs on a version tag and can also be started by hand. It
   runs the full check set, builds both programs for x86_64-pc-windows-msvc so that they need
   no extra runtime, and makes one zip with both programs, LICENSE, LIMITS.md and the
   licences of our dependencies.
2. Add a SHA-256 checksum and a build attestation. Pin actions to commit hashes, and give each
   job only the permissions it needs.
3. The workflow makes a draft. Only Charlie publishes.
4. Before the repo goes public, search the whole history for secrets, personal paths, and
   anything read from a real drive. Report what is found, and that commits show Charlie's
   name and email address. Charlie decides, and is the one who makes the repo public.
5. Update the README: how to download, run and check it. Say plainly that it is not signed, so
   Windows will warn that the publisher is unknown, and what to compare before accepting.

Verify: the full check set; a trial run makes a draft; its zip passes the checksum and
`gh attestation verify`; both programs start on a PC or Windows Sandbox without Rust. Report
the size of the zip and anything that Windows or its antivirus says about it.
```

## Stage 6 Report

**Done by Claude. Charlie made the repo public.** The trial `v0.1.0-rc.2` is a draft that only Charlie can see. Nothing is published.

**1. The workflow** is `.github/workflows/release.yml`. It runs on a tag that starts with `v`, or by hand once it is on `main`.

| Job | What it does | Rights | Trial |
|---|---|---|---|
| check | The same checks as CI | read | passed |
| build | `scripts/package.ps1`: builds both programs and makes the zip and its checksum | read | 44 s |
| start | Starts both programs in a plain Windows Server 2025 container | none of its own | 4 min 47 s, nearly all for downloading Windows |
| attest | Signs where the zip came from | attestations | 8 s |
| draft | Checks the checksum, then makes the draft | write releases | 4 s |

- No job that runs our code can write anything. All actions are pinned to commit hashes.
- The tag must match the version in `Cargo.toml`. The script also runs on any PC, so the zip can be made without GitHub.
- The zip has both programs, `LICENSE.txt`, `LIMITS.md`, and the licences of `windows-sys`, `windows-link` and Rust's own library. The script stops if a dependency has no licence file that it knows.

**2. The trial zip** is 488,166 bytes. It was downloaded from the draft and then checked:
- The checksum and `gh attestation verify` pass. Verifying another file with it fails.
- `whatfilled.exe` is 396,800 bytes and `whatfilled-helper.exe` 326,656.

**3. Without Rust.** This PC has Windows Home, which has no Windows Sandbox. The "start" job does it instead: that Windows has neither Rust nor the Visual C++ runtime. `whatfilled --version` and the helper's refusal to run by hand both work there. A full run on another PC was not tried.

**4. What Windows says:**
- Defender (signatures 1.467.78.0) finds nothing in the zip or in the programs.
- A copy with the mark that browsers put on downloads: the command itself starts without a warning. Before the admin prompt, a blue window says "Windows protected your PC". After "More info" and "Run anyway", it works. That was one run, on Charlie's PC. The README explains it, and how to avoid it with "Unblock".
- The admin prompt says "Unknown publisher".

**5. The search of the whole history** (17 commits, every file ever added, and the one pull request), by patterns and with no special tool:
- No keys, passwords, tokens or account numbers. No personal paths, and no computer name.
- The test volume holds no names of people or of this PC, and no account numbers.
- Nothing read from a real drive except counts, sizes, times and the kinds of files, in these reports.
- Visible to everybody now: Charlie's name and email address on every commit, "Co-Authored-By: Claude" lines, and one link to a Claude session. Charlie was told this before making the repo public.

**What went wrong first:** `v0.1.0-rc.1` built and signed, but GitHub refused to make the draft (error 403). The step named a commit for a tag that already existed, and leaving that out fixed it. That tag is deleted. Its signature can't be taken back, but there is no download that goes with it.

**The CI result of Stage 5** (`9ad76ca`): CI and fuzzing were green.

**Verify (local):** format, clippy, the wasm32 build, `cargo deny check` and all 123 tests pass. The CI result of this commit is added with Stage 7.

---

# Stage 7 — Coherence + Verify

```
Check that the programs, the documents and the claims agree, then release.

1. Run the full check set from a fresh clone.
2. Check every promise in PLAN.md against the code. For "read-only", list every place where a
   volume is opened and with what rights. Do not claim "offline" beyond "no network code".
3. Read README, LIMITS and DEPENDENCIES against the code. Remove any claim that is not proven.
   State accuracy as what was measured, on how many drives.
4. Walk through it as a stranger: download the draft, check it, run it, read the answer. Note
   anything confusing, and fix it.
5. Update NOW.md: move the command into the working list, record open problems, and point to
   V3 (window, live demo, launch).
6. When Charlie says so, and not before: tag v0.1.0 and publish the draft.

Verify: the full check set; CI green; the published zip passes the checksum and
`gh attestation verify`. Report anything that was skipped and why.
```

## Stage 7 Report

**Done by Claude. `v0.1.0` was published on 2026-12-19, after Charlie said so.** The result is in part 6.

**1. Fresh clone** from GitHub: format, clippy, the wasm32 build, `cargo deny check` and all 123 tests pass.

**2. The promises in `PLAN.md`**

| Promise | What the code does |
|---|---|
| Read-only | One place opens a volume: `SectorReader::open_drive` in `crates/helper/src/drive.rs`, with `File::open`, which asks for read access only. Before the prompt, `check_drive` asks Windows for the drive's type and file system, as a normal user. Neither program creates, writes, renames or deletes a file. The helper opens one other thing, the pipe |
| Offline | No network code. Neither program uses a network library of Windows, and no dependency has one. Nothing more than that is claimed, and no traffic was captured |
| Small | `windows-sys` is the only dependency from outside (with `windows-link`, which it needs). The parser and `crates/arrivals` have none |
| Correct | Measured on one test volume and one real drive. The test volume is repeated with one command, and the real drive with `probe C: compare` |
| Honest | `LIMITS.md` has every case that was found |
| Little code with admin rights | The helper program is 63 lines. Unsafe code is in one file, which the helper program does not use |

The `probe` example, which is not in the release, also opens the volume for reading only. With `compare` it starts two Windows tools, and one of them makes Windows write its cache to the disk.

**3. Claims corrected in the README:**
- The comparison with Windows left out 8 folders that even an admin can't open. It now says so.
- WinDirStat shows 7% more than our total, not 6%. (The 6.3% in the Stage 2 Report is a part of WinDirStat's number.)
- Accuracy is stated as measured on one drive, with a request to report others. The need for up to 800 MB of memory is in there too.

**4. As a stranger,** with the draft `v0.1.0-rc.2` and only the README. Fixed along the way:
- PowerShell prints the checksum in capitals and the file has small letters. The README says that this doesn't matter.
- `gh attestation verify` needs a GitHub account to sign in with. The README says so.
- "Open a terminal in that folder" did not say how.
- Not fixed: a double click on `whatfilled.exe` opens a window that closes at once. V3's window is the answer to that.

**5. `NOW.md`** describes the command, lists what is open, and points to V3.

**6. The release.** The branch was merged into `main` first, so that the release links to the right README. Then [`v0.1.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.1.0), built from `a6e401c`, was published. The zip was downloaded again from its public address, without signing in:
- It is 488,166 bytes, the same bytes as the draft, and the checksum passes (`d904aa7a…a3148a0b`).
- `gh attestation verify` passes, for this repo's release workflow, the tag `v0.1.0` and the commit `a6e401c`. Verifying another file with it fails.
- `whatfilled.exe --help` runs from that copy. The full run on C: was done with the draft, not repeated.

**Skipped:** a try by somebody who is not Charlie (`PLAN.md` plans it for V3), and a full run on a second computer.

**The CI result of Stage 6** (`37ce0f4`): CI and fuzzing were green.

**The CI result of Stage 7** (`a6e401c`) and of the merge into `main` (`2cd648b`): CI and fuzzing were green.

---

# After These Stages
- Anyone with an NTFS drive can download WhatFilled, run one command, and see what arrived and what may have grown, on the first run.
- **V3 — window, demo and launch:** a Tauri treemap with a time slider, built on the same helper and the same `crates/arrivals`; the parser compiled to WebAssembly for the portfolio demo; and a winget submission.
- Still deferred on purpose (see `PLAN.md`): the USN journal, saved scans, the backup checker, code signing, and any feature that changes files.
