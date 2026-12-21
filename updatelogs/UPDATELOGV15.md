charlie

# WhatFilled — v0.6.0 4/4: Downloaded, and the Release
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` ("New for v0.6.0", "Open", "Next") and the part of `docs/design.md` about tabs. V12 to V14 are done: gone files by name, the map's borders, pink, tabs and Age. Don't redo them. The parser already lists the names of each file's extra streams (`alternate_streams` in `crates/ntfs/src/listing.rs`), and the helper sends them. This is log 4, the last of the v0.6.0 set.

**Downloaded = a file with the `Zone.Identifier` stream, the mark that Windows and browsers put on files from the internet.**

This log builds that map and releases v0.6.0. It does **not** read where a file came from, start the USN journal, or send anything to winget without Charlie's word.

## Decisions
- **Only whether the mark is there.** What is in it can have the address of a download. That is private, so it is never read. The mark can also be from a local network, so the page says "marked as downloaded".
- **At least this much.** Many programs, such as game launchers, set no mark, and it can be removed. The page never says that the rest was not downloaded. Confirmed by Charlie on 2026-12-21.
- **One new colour, teal,** filled by share as orange is. A file has the mark or not, so a scale from green to red would have nothing to show between the two. Age has that scale (V14). Proposed by Claude.
- **The whole drive, all dates.** No slider in this tab.
- **The second person's test comes before publishing** (Charlie, 2026-12-21: "after changes"). If it has not happened, stop at the draft and ask Charlie.
- **The only release build of v0.6.0** is in Stage 4. It takes about 23 minutes.
- Release log, four stages.

Stages 3 and 4 need Charlie at the PC.

---

# Stage 1 — The Downloaded Map

```
1. In crates/arrivals, as pure logic: whether a file has a stream named Zone.Identifier, in any case
   of letters. The bytes that count are the file's own on the disk, as elsewhere.
2. A question "downloaded" in ui/bridge, with the number of the map: the total, the bytes for each
   block, and the largest marked files, with the same limit as the other lists.
3. The tab "Downloaded": teal by share, its key, a large line such as "At least 48 GB is marked as
   downloaded", and the largest files, whose rows lead to the map as in "Arrived".
4. Colours for light, dark, more contrast and forced colours, told apart from the green of Age.
5. Give some files of the made-up disk the mark, so that the demo shows it. Tests in Rust, for the
   bridge and in the browser.

Verify: fmt, clippy and tests for both workspaces, the demo build, node --test, the browser test.
Look at light, dark, forced colours and 360 pixels. Report what the page says, word for word.
```

## Stage 1 Report

_Pending._

---

# Stage 2 — Documents and Version

```
1. Version 0.6.0 in both workspaces and all lock files, as V11 did for 0.5.0.
2. README.md: the maps in a few words. LIMITS.md: what the mark can't say. Read all of LIMITS.md
   against what the app does now. PLAN.md: v0.6.0 in the build order.
3. Make the demo's two pictures (ui/demo/still-*.webp) again, with their descriptions in README.md
   and fallback.html.
4. scripts/try-window.ps1: read every name of a button or text that it waits for against the page.
   A wrong one cost V11 two release builds.
5. Run the full check set for both workspaces, from a fresh clone.

Verify: all checks green here, and CI and fuzzing green on this commit. Report anything skipped.
```

## Stage 2 Report

_Pending._

---

# Stage 3 — On a Real Drive, and the Second Person

```
1. Build the window here. With Charlie: read C:, look at every tab, delete a file of more than 1 MB,
   read again, and find it by name and in pink. Note the times and the most memory beside those of
   V10 Stage 5.
2. The test with a second person: they find out what filled their own drive without help. Watch
   whether they see the tabs, click the rows, and understand pink and the colours of Age.
3. Fix what stopped someone. What only confused them gets a fix if it is small, or else goes under
   "Open" in NOW.md with what was seen. If the test did not happen, say so and go on.

Verify: the checks for what was changed. Report what each finding became, in the words they used.
```

## Stage 3 Report

_Pending._

---

# Stage 4 — The Release

```
1. After the merge into main, on Charlie's word: tag v0.6.0, which makes the draft. Check the draft
   against SHA256SUMS.txt and with gh attestation verify, and write short release notes.
2. Publish only on Charlie's word, after the second person's test or with Charlie's clear decision to
   go without it.
3. Then download both files from the public release and check them again. Put the version, the URL
   and the setup's checksum into scripts/winget, and run winget validate. Send nothing to winget.
4. NOW.md: V15 in the table, "New in v0.6.0", and what is next.

Verify: CI, fuzzing and the release build green on the tag; winget validate passes. Report the
checksums and the results of the attestations.
```

## Stage 4 Report

_Pending._

---

# After These Stages
- v0.6.0 shows one drive in four ways: what arrived, what changed, how old it is, and what was downloaded.
- **Next:** the winget request on Charlie's word, then SignPath once people use it (`NOW.md`).
- Still deferred: the USN journal and the backup checker (`PLAN.md`), and the size against the space on the disk as a line in the details.
- Residue goes here, not into tickets.
