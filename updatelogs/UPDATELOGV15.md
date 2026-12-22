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

**The mark** is found by `is_marked` in `crates/arrivals/src/downloaded.rs`: one of a file's extra streams has the name `Zone.Identifier`, in any case of letters. `downloaded` adds up all files that have it, with the bytes that they take on the disk, as elsewhere. A file with several names counts once, and folders never count. No date matters. Nothing of WhatFilled ever has what is in the mark: the parser gives only the name and the size of a stream.

**The question** is `{"ask":"downloaded","map":1}`. The answer has the total for the drive, the 100 largest files with their path, label and arrival, how much the others are, and the bytes with the mark for each block of the map. The details of a file have `is_marked` now. The list is made by the same function as the one of the biggest new files. For the made-up list with 2 million files and folders, of which one in ten has the mark, and 2,695 blocks, it takes 26 ms (the median of 9, the longest 29), and 54,182 bytes. It is asked once for each map or change to the tab.

**The tab** is one more entry in `tabs`, and it is there after one reading already. The map is lit by the same function as in "Arrived". The attribute `data-tab` on the panel makes that teal.

**What the page says,** word for word, on the made-up disk:
- "At least 41.5 GB is marked as downloaded"
- "In 444 files on C:, which has 97.3 GB free of 500.0 GB."
- "Browsers and Windows mark files from the internet. Many programs, such as game launchers, set no mark, and it can be removed."
- Above the map: "Marked as downloaded". In a folder's line on the map: "Downloads · 41.5 GB marked".
- Above the list: "Largest files marked as downloaded". Below it: "The mark can also be from a local network. WhatFilled only looks whether it is there, and never at what is in it, because that can be the address of the download."
- In the details of a file: "It is marked as downloaded.", or "It is not marked as downloaded, which does not say where it is from." Of a folder: "41.5 GB in it is marked as downloaded.", or "Nothing in it is marked as downloaded."
- Without any such file: "Nothing is marked as downloaded", and no list.

**The colours:** `#0b7d7c` in light and `#2fb3ab` in dark, with 5.0 and 6.9 to 1 to the page and to the names on them. With more contrast, `#005e60` and `#5fe3d9` (7.6 and 11.4). The nearest colour of Age is at least 12 away (OKLab × 100), also with protanopia, deuteranopia and tritanopia. In Windows' contrast themes, it is Windows' own colour for what is selected, as in "Arrived": the two are never on the map together.

**The made-up disk:** four of five downloads have the mark, and so do the unzipped photos, because Windows gives them the mark of the archive. The games have none, as from a launcher. The mark is in the record itself, so no size changed.

**Found by a picture:** at 360 pixels, four tabs needed two lines. They have less room at their sides there now, and fit into one.

**Tests,** 5 new ones: the name of the stream in all kinds of letters and names that are only similar, a file with two names, the sum for each block of the drive and the two groups, the question with more files than the list has room for, and the made-up disk. `questions.json` has the question three times, so the WebAssembly is checked with it too. The browser test has one new part, and the test of the tabs by keyboard has the new one.

**Checked:** fmt, clippy and all tests in both workspaces (205 and 36), the WebAssembly build, the demo build (162,652 bytes as a download), 31 tests with `node --test`, and the browser test in Chrome 159 (14 parts). Looked at in light, dark, more contrast, forced colours and at 360 pixels, where nothing is wider than the page. Firefox was not tried here: CI does that. Not tried in the window or on C: yet, that is Stage 3.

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

**1. Version 0.6.0** in both workspaces and in every dependency on our own crates, 12 `Cargo.toml` files in all. In the three lock files, only our own entries changed: 6 in `Cargo.lock`, 8 in `ui/Cargo.lock` and 2 in `crates/ntfs/fuzz/Cargo.lock`. The names of the downloads in `README.md` and the example in `scripts/try-installer.ps1` have it too. `scripts/winget` still has 0.5.0, because it needs the checksum of the public setup (Stage 4). From the merge until v0.6.0 is published, `README.md` on `main` names downloads that are not there yet, as it was before v0.5.0.

**2. The documents**
- **`README.md`:** a point for "Downloaded", beside the one for "Age". "What runs as admin" says now that the names of extra data streams are sent too, such as the mark of a download, but never what is in them. That was so since V2, but nothing on the page used it.
- **`LIMITS.md`:** two new points. The mark is "at least that much": what sets none, how it is removed or lost. And it doesn't say where a file is from: a local network, or the archive that it was in, and what is in it is never looked at. All of the other points were read against the app as it is now, and still hold.
- **`PLAN.md`:** v0.6.0 is number 7 of the build order.
- `docs/design.md` had its part in Stage 1.

**3. The two pictures** are new, with the tabs, the thinner borders and 97.3 GB free. They are 61 pixels higher than before, 1200 × 963, because the tabs belong to what they show. The descriptions in `README.md` and `fallback.html` name the tabs and the new number.

**4. `scripts/try-window.ps1`** waits for these, and all of them are still on the page: the buttons "Read C:" and "Back to the start" (`ui/page/start.js`), and the ids `answer`, whose text must have "arrived" in it, and `arrived` (`ui/page/index.html`). After a first reading, "Arrived" is still the tab that is open, so the text fits. Nothing to change. The script itself was only read here.

**5. From a fresh clone** in a temporary folder, all green: fmt, clippy, `cargo deny check` and all tests in both workspaces (205 and 36), the WebAssembly build, the demo build (162,813 bytes as a download), 31 tests with `node --test`, and the browser test in Chrome 159 (14 parts).

**Skipped:** Firefox and Linux here, CI has both. CI and fuzzing run on the push of this commit, so their result can't stand here: it is in the report of Stage 3.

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

**On C: everything worked, and nothing had to be fixed. The test with a second person has not happened:** Charlie said on 2026-12-21 that it can't be done for a few days. So no program code changed in this stage, and Stage 4 stops at the draft, unless Charlie decides to go without the test.

**1. How:** the three programs were built here with the release settings, without the installer, into a temporary folder. Charlie accepted two admin prompts. As in V10, a script pressed the buttons through WebView2's debugging port, which is switched on for the test only, and another sampled the memory about every 0.25 s. Both print only numbers and WhatFilled's own words.

**The changes,** made between the two readings in a test folder that is deleted again:

| Change | Made | Found |
|---|---|---|
| A new file | 200 MB | New, 200 MB |
| A file that grew | 100 MB, then 250 MB | Grew by 150 MB, "now 250 MB" |
| A deleted file | 300 MB | Gone, 300 MB, **by its name and old path** |
| A renamed file | 50 MB | In none of the lists |

The large line said "Since 18:07: 351 MB new or grown, 300 MB gone". The row of the gone file led to its folder, with "Gone, 300 MB from … itself" above the map. On the map of the whole drive, 3 blocks had the **pink** edge: besides the test file, 11 small ones were gone from other folders. Windows' free space was 51 MB less, and the files add up to about 51 MB more.

**Measured,** beside V10's Stage 5. The two can't be compared strictly: C: has 930.5 GB now, and had 459.9 GB then.

| | V10, first | V10, second | Now, first | Now, second |
|---|---|---|---|---|
| From the click to the answer, with the prompt | 45.8 s | 39.2 s | 18.6 s | 17.4 s |
| The prompt was answered after | 7.5 s | 7.8 s | 3.7 s | 2.9 s |
| Most memory, private, everything together | 918 MB | 980 MB | 876 MB | 946 MB |
| Most memory, working sets | 1,109 MB | 1,184 MB | 964 MB | 1,099 MB |
| The window stopped responding | never | never | never, in 63 samples | never, in 62 |

So the names of gone files, the tabs and the new map did not make the window need more, and a second reading still needs about 70 MB more than a first one.

**What the tabs say about C::**
- **Arrived:** 92.9 GB in the last 7 days, in 229,618 files, and 51 large files may have grown.
- **Age:** up to 30 days 219.0 GB, 30 days to 6 months 338.0 GB, 6 months to 1 year 157.3 GB, 1 to 2 years 185.8 GB, more than 2 years 351 MB, unknown nothing. So the large line is about a very small step here: "351 MB has not changed for more than 2 years". It is true, but it says little.
- **Downloaded:** "At least 43.6 GB is marked as downloaded", in 64,384 files.

**What Charlie said,** after going through all tabs by hand: **all good.** That 43.6 GB are marked as downloaded **makes sense.** On the open question from V13, orange or blue for what grew: **keep orange.** So `docs/design.md` is right as it is.

**Also seen:** this PC has more drives than C: now. The first screen says beside E: "The device is not ready", and beside F: that it is not an NTFS drive, with what to do about each. `NOW.md` had that under "Open". D: can be read, and was not. The window closed properly after two readings, and its temporary folder was gone.

**2. The second person:** did not happen, see above. It stays first under "Next" in `NOW.md`.

**3. Findings:** none to fix. `NOW.md` has what this stage settled, and no longer lists it as open.

**Checked:** only documents changed, so nothing was tested again. CI and fuzzing are green for Stage 1 (`29591cc`) and Stage 2 (`c488746`), with Firefox and Linux.

**Not filed:** the large line of Age about a small step changes something that a user sees, but Charlie looked at it on this drive and found it good. It is under "After These Stages".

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

_In progress (red)._ Nothing failed. The draft of v0.6.0 is made and checked, and **not published**: Charlie chose on 2026-12-21 to merge, tag and draft, and to wait with publishing for the test with a second person, which can't be done for a few days.

**1. Done.** Merged into `main` as `2ab793b`. CI and fuzzing were green there, and then `v0.6.0` was tagged on it. The release build took 20 minutes, and all 14 jobs passed the first time. On GitHub's Windows, the window from the zip read C: in 22.6 s, and the installed one in 30.1 s. The installer took 1.6 s, and nothing was left after uninstalling. Without WebView2, the message came.

The three files of the draft were downloaded here:

| File | Bytes | SHA-256 | Checksum | Attestation |
|---|---|---|---|---|
| `whatfilled-v0.6.0-windows-x64-setup.exe` | 2,317,878 | `ee5205437ac4865dc05356cc0fea09d2149142c3e69f7811248913ba034ad0f0` | OK | OK |
| `whatfilled-v0.6.0-windows-x64.zip` | 3,309,263 | `237a30cf9fd3fc2b34e9e7241d07c200f90f244f6b8db560993a562e3a55595f` | OK | OK |

Both attestations name this repo, its `release.yml` and the tag `v0.6.0` at `2ab793b`. The draft has short release notes: the tabs, what is gone by name, and the map.

**What is left, in this order:**
1. The test with a second person, or Charlie's clear decision to go without it. If it finds something to fix, fix it first. The tag and the draft are then of the old code: with Charlie's word, delete both, and tag the new commit.
2. Publish the draft on Charlie's word: `gh release edit v0.6.0 --draft=false --latest`.
3. Download both files from the public release and check them again, as above.
4. In `scripts/winget`: the version, the URL, the release notes, the licence and the setup's checksum, then `winget validate`. Send nothing to winget.
5. `NOW.md`: V15 in the table, "New in v0.6.0", and what is next. The ledger to `done`, and this log into `updatelogs/archive`. Then the real report here, and `stage4v15`.

Until it is published, `README.md` on `main` names the downloads of v0.6.0, which are not there yet. Releases still has v0.5.0.

---

# After These Stages
- v0.6.0 shows one drive in four ways: what arrived, what changed, how old it is, and what was downloaded.
- **Next:** the winget request on Charlie's word, then SignPath once people use it (`NOW.md`).
- Still deferred: the USN journal and the backup checker (`PLAN.md`), and the size against the space on the disk as a line in the details.
- Residue goes here, not into tickets.
- On C:, only 351 MB is older than 2 years, so the large line of Age is about a very small step there. It is true, and says little.
- In "Downloaded", the marked files on C: are 64,384. Which programs or archives most of them came with was not looked into.
