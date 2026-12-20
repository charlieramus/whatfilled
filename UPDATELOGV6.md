charlie

# WhatFilled — v0.3.0 3/3: Copy the Answer, and Release
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` first, then `PLAN.md`. V4 added labels and V5 the biggest day, both merged and not released. **The answer can't leave the window**: to ask a friend or a forum for help, people have to take a screenshot or type it. The command prints text (`crates/cli/src/report.rs`), and the page has the same answer from the `lists` question. `crates/cli/tests/words.txt` keeps the words of both the same. This log is 3 of the v0.3.0 set (V4 say what things are → V5 the biggest day → V6 copy as text, and the release).

**Copy as text = the two answers for the chosen period, written as the command writes them, shown first and then put on the clipboard.**

This log builds only that, and release `v0.3.0`. It does **not** build files to save, CSV or JSON, pictures, links to share, or anything that sends the answer somewhere. Saved scans are under "Won't do" in `PLAN.md`.

## Decisions
Proposed by Claude. Charlie chose the three features on 2026-12-19, and has not reviewed the details yet.

- **WhatFilled stays temporary.** Charlie decided this on 2026-12-19: it keeps no scan and no history. This feature writes no file either. The only thing that leaves the window is text that the user has seen and copied.
- **Seen before it is copied.** The button opens a box with the whole text. A second button copies it. Above it stands one sentence: folder and file names can say private things, so read it first.
- **The box can be edited,** so that anybody can remove a line. There is no button to hide names automatically: it would miss some, and people would trust it.
- **The same form as the command,** with the same number of lines (8 places, 5 large files), the same sentences and the labels. Both are tested against one shared file with the expected text.
- **Made in the page,** from the answer that it already has. No new question, and no new right for the page in the window.
- **Copying can fail,** such as in the demo inside another page with `sandbox`. Then the text is selected, and the box says to press Ctrl+C.
- **Windows can keep what was copied** in its clipboard history, and on other devices if the user has switched that on. That is Windows' own setting. `LIMITS.md` says it.
- **No advertising** in the copied text.
- **One sitting on Charlie's real drive** for all three features, before the release.
- **winget gets `v0.3.0`,** and `v0.2.0` is never sent. Charlie decided this on 2026-12-19.
- Medium feature, with a release: four stages.

---

## Before Stage 1 (Charlie, once)
- V4 and V5 are merged. Create `updatelog/v6` from `main`.

Stage 3 needs Charlie at the PC, for an admin prompt and to look at the real answer. In Stage 4, the merge, the release and the winget request each wait for Charlie's word.

---

# Stage 1 — The Same Text as the Command

```
Write the answer as text in the page, exactly as the command does. No button yet.

1. Put one answer and the text that belongs to it into a file that tests on both sides read, beside
   crates/cli/tests/words.txt. It has labels, more places than fit, more large files than fit, and all
   three lines of NOT COMPLETE.
2. crates/cli/src/report.rs is tested against that file. The command's text does not change.
3. ui/page: a pure function that makes the same text from the answer of the `lists` question. It uses
   text.js for sizes, dates and names.
4. The command only knows "since". The page also has periods with an end, so it needs a first line for
   those, and the sentence that files that changed again later are missing.
5. Names from the drive must not be able to add a line or change how the text looks. `safe` does that
   now. Test it on this text too.

Verify: the full check set for both workspaces, and node --test for ui/page-tests/page.test.mjs. New
tests: the shared file on both sides, a period with an end, nothing arrived, and a hostile name.
```

## Stage 1 Report

**Done. `report` in `ui/page/report.js` makes the same text as the command. There is no button yet, and nothing uses it.**

**Started before V5 was merged,** at the same time as V5's Stage 1, to save time. So this stage changes no file that V5 changes: the tests are in `ui/page-tests/report.test.mjs` and not in `page.test.mjs`, and CI runs both. V5 was merged before the commit, so the branch starts at `main` with V5 in it.

**The shared file** is `crates/cli/tests/report.txt`. It has three parts, and each step between them is tested:

| From | To | Tested in |
|---|---|---|
| the files on a drive | the text | `crates/cli/src/report.rs` |
| the files on a drive | the answer to `lists` | `ui/bridge/tests/ask.rs` |
| the answer to `lists` | the text | `ui/page-tests/report.test.mjs` |

The middle one was not in the plan. Without it, the answer in the file could become different from what the page really gets. The file has 11 places, 7 large files, labels in both lists, and all three lines of NOT COMPLETE. In `report.rs` only a test is new, so the text of the command is the same as before.

**A period with an end,** which the command doesn't have:

```
D: from Dec 3 00:00 until Dec 10 00:00
...
MAY HAVE GROWN: 1 large file, there before and changed in this period
      1.0 GB  Dec 9  D:\b
These are full sizes and last changes. How much a file grew can't be measured.
Windows keeps only the last change of a file. Files that changed again after this period
are missing here.
```

- It says "until Dec 10 00:00" and not "to Dec 9", because the command's first line has the time too, and V5 can choose a part of a day.
- The last sentence is the one on the page, which a test checks. It is also there if no large files are left, because that is when it matters most.

**The page's answer is longer than the text:** up to 100 places and files, and a number for the rest. Both are added up, so "in 1,492 other places" is right for a full drive too.

**Names:** line breaks, control characters and marks that turn the text are replaced, and a hostile name adds no line. HTML stays as it is, because this is text for a box and a clipboard. Stage 2 must put it in as a value, never as HTML.

**Verify:** format, clippy and `cargo deny check` pass for both workspaces, and the WebAssembly build and the demo build too. All tests pass: 157 and 15 with Rust, and 24 with `node --test`. New are 2 with Rust and 7 with Node. They ran on the state with V5 in it. Not run here: the browser test, which runs on CI. This stage changes nothing that can be seen on the page. The checks that `/verify` lists ran directly, because it does not finish on this computer (see the reports of V4 and V5).

---

# Stage 2 — The Box and the Button

```
Let the user see the text, change it, and copy it.

1. A button "Copy as text" near the two lists. It opens a <dialog> with one sentence about private
   names, the text in a box that can be edited, "Copy" and "Close". Follow docs/design.md.
2. The text is for the period that is chosen at that moment, and waits for its lists if they are not
   there yet.
3. Copy what is in the box, with the changes of the user. Say "Copied" so that a screen reader hears
   it too.
4. If the browser refuses, select the text and say to press Ctrl+C. Try that in the demo inside
   another page, with the frame from docs/demo.md.
5. The window: find out whether WebView2 asks a question of its own when something is copied, and
   whether the content security policy or a permission is in the way. Do not add a right for the page
   without telling Charlie.
6. Closing the box forgets the text. Escape closes it, and the focus goes back to the button.
7. Look at it in light, dark, a contrast theme and at 360 pixels.

Verify: the full check set for both workspaces, the demo build, and all tests with node --test. Add the
box to the browser test, which runs on CI. Report what WebView2 did.
```

## Stage 2 Report

**Done. "Copy as text" below the two lists opens a box with the whole text. It can be read and changed there, and "Copy" copies what is in it. WebView2 asks nothing, and no new right for the page was needed.**

**How it works**
- **The sentence above the text:** "Folder and file names can say private things, so read the text first and take out what nobody else should see."
- **The period** is the one that is chosen when the box opens. If its lists are not there yet, the box opens empty, "Copy" can't be pressed, and the text comes with the lists. While the box is open, the page behind it can't be used, so the period stays the same. No question is asked for the text.
- **After copying** it says "Copied.", also to a screen reader. A change in the text takes that away again, because it would not be true any more.
- **If the browser refuses,** the text is selected, and it says: "The browser did not allow this. The text is selected, so press Ctrl+C."
- **Closing,** with the button or Escape, empties the box, and the focus goes back to "Copy as text".
- **Long paths go on in the next line** and are not cut off, so that everything can be read before it is sent. This changes only how it looks, not what is copied.
- **Spelling check and writing suggestions are off in the box.** Some browsers send text to a server for them, and this text has names from the drive in it.

**What WebView2 did** (159.0.4402.55). The real window was started without reading a drive, and the page got the answers of the made-up disk from outside, so no admin prompt was needed:
- The permission to write to the clipboard is "granted" from the start, without a question. The page counts as secure, and the content security policy is not in the way.
- A click on "Copy" passed the permission check. The test then stopped the copy on purpose, so that it did not replace what was on Charlie's clipboard. Windows' counter for the clipboard was the same before and after.
- **So one step is not proven yet:** that the text really arrives on the clipboard. Stage 3 does that, when Charlie pastes it into Notepad.

**The demo inside another page,** with the frame from `docs/demo.md`, in Edge: the frame has no right to copy, so the text gets selected and the box says to press Ctrl+C, as planned.

**Looked at** in Edge without a window, with real key and mouse events: light, dark, a contrast theme, and 360 pixels. All 46 checks pass, with opening by Enter, Tab to "Copy", changes, Escape, a period whose lists are not there yet, closing before they are, and the biggest day of V5. At 360 pixels the box was 30 pixels too high at first. Now the text gets smaller instead. No errors of the page, and nothing is wider than it.

`docs/design.md` has the place of the button and a rule for the box.

**Verify:** format, clippy and `cargo deny check` pass for both workspaces, and the WebAssembly build and the demo build too. All tests pass: 157 and 15 with Rust, and 24 with `node --test`. CI and fuzzing are green for Stage 1 (`02a5d6c`). **Not run here:** the new steps in `browser.test.mjs`, which run on CI in Firefox and Chrome: copying a changed text, a refusal, Escape, and the box inside another page. A real screen reader and a phone were not tried.

---

# Stage 3 — All Three on a Real Drive

```
Charlie uses the three features on C:. Nothing from the drive goes into a report: no names and no
text that was copied, only counts, sizes, times and what Charlie says.

1. Build the release programs and start the window. Charlie accepts the prompt.
2. Labels: how many of the first 8 places and of the large files have one, for 7, 30 and 90 days.
   Charlie says whether each one is right. A wrong one is fixed or removed.
3. The biggest day: does the number match the lists, and is it a day that Charlie can explain?
4. Copy as text: compare it with the command for the same period. Small differences come from the
   time between the two. Charlie pastes it into Notepad and says whether it is something they would
   send to somebody.
5. Measure the slider, the lists and the memory as in Stage 6 of V3, and compare.
6. Check the claim "it keeps nothing": which files are left after closing, and whether the temporary
   folder of WebView2 ever has names from the drive in it while the window is open. If it does, find
   out what is left after a crash, and write down what is true.

Verify: the full check set. Report the numbers, and what Charlie said.
```

## Stage 3 Report

**Done. Charlie accepted two admin prompts and tried all three features on C: (393.8 GB in 1.5 million files). The labels are right, Charlie can explain the biggest day, and would send the copied text to somebody. One thing was found that nobody had looked at: what a crash of WebView2 can leave behind (see 6).** No program code was changed.

**2. Labels**

| Period | First 8 places | All places | First 5 large files | All large files |
|---|---|---|---|---|
| 7 days | 0 | 1 of 26 | 3 | 3 of 17 |
| 30 days | 0 | 1 of 25 | 3 | 3 of 15 |
| 90 days | 1 | 2 of 23 | 2 | 2 of 17 |

Charlie says that each one is right. They help with the large files, and say little about what arrived: most of that is in places that no maker describes.

**3. The biggest day:** Dec 19 with 25.4 GB, for 7, 30 and 90 days. The lists were asked for every single day of the three periods, and they give the same day and the same size. The line in the window was compared for 7 and 30 days, also after a click on it. There is no button for 90 days, so there only the lists were asked. Charlie can explain the day.

**4. Copy as text,** against the command for the same period, since a midnight: 26 lines each, and 25 of them are the same. The other one has the total, 66.5 GB in 271,199 files in the window and in 271,201 in the command, which read the drive a minute later. Charlie copied the text and pasted it into Notepad, and all of it was there. That was the step that Stage 2 could not prove.

**5. Measured,** beside Stage 6 of V3

| | V3 | Now |
|---|---|---|
| From the click to the answer, with the prompt | 23 and 25 s | 40 s |
| Most memory, everything together | 893 MB private, 1,064 MB working sets | 886 MB private, 1,071 MB working sets |
| Most of each | helper 406, window 525, WebView2 276 MB | helper 419, window 544, WebView2 238 MB |
| The window stopped responding | never, in 302 samples | never, in 418 samples |
| Slider to the next picture, 60 steps | median 17 ms, worst 20 ms | median 17 ms, worst 53 ms |
| Going into a folder, 6 folders | median 39 ms, worst 47 ms | median 54 ms, worst 80 ms |
| The two lists | 52 ms for a day, 386 ms for 8 years | 54 ms for a day, 515 ms for 8 years |

- **Reading took longer,** 35 of the 40 seconds, and the command needed 48 s right after it. This log and the two before it changed nothing in the parser or the helper's reading, so it is probably the drive or what else the PC was doing. That was measured once and not looked into. It is inside what `README.md` says, half a minute to a minute and a half.
- The rest is a little slower too, and still feels immediate.

**6. "It keeps nothing"**
- **While the window is open,** its temporary folder has about 125 files. They were searched for 51 paths and names that the page shows, as text, inside JSON and as a web address, in UTF-8 and UTF-16. None was there, before and after Charlie's trial. 11 files can't be read while the window is open.
- **After it was ended by force,** all 139 files could be read, and no name was in them. The folder stays until the next window starts, which removed it.
- **After closing,** the folder is gone. A watch on `AppData` and `ProgramData`, without reading a drive, saw no file of the window's anywhere else.
- The search was tested: it finds a name that was put there on purpose, and the title of the page. It can't see into compressed data.
- **If WebView2's own part crashes,** it writes a piece of its memory into that folder, about 6 MB. This was tried on the made-up disk only, because the real one could have been sent away: none of its 12 names was in there, but the title of the page was, so names are possible. Closing the window removes it.
- **Windows can send such a piece to Microsoft,** if its settings for diagnostic data allow that. [Microsoft's page](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2environmentoptions.iscustomcrashreportingenabled) says that it goes by the consent of the user, and that a setting of WebView2, `IsCustomCrashReportingEnabled`, stops it. Tauri has no way to set that, and two switches of Chromium (`--disable-breakpad`, `--disable-crash-reporter`) did not stop the file from being written. Whether something was sent in the tests was not checked.
- **So what is true:** nothing is kept after the window closes. It is not true that nothing can ever leave the PC after a crash. `LIMITS.md` says so now, and Stage 4 has to word the promise in `README.md` to fit.
- Not tried: a crash of `whatfilled-window.exe` itself, where Windows can make a report of its own. Windows' list of started programs and the page file are outside of what a normal user can check.

**Verify:** format, clippy and `cargo deny check` pass for both workspaces, and the WebAssembly build and the demo build too. All tests pass: 157 and 15 with Rust, and those of the demo and the page with `node --test`. CI and fuzzing are green for Stage 2 (`df77ee7`). Only `LIMITS.md` and this log changed.

---

# Stage 4 — Coherence + Release

```
Check that the programs, the demo, the documents and the claims agree, then release v0.3.0.

1. Run the full check set for both workspaces from a fresh clone.
2. Version 0.3.0 in both workspaces, and in the lock file of the fuzzer.
3. README.md: the three features in a few words, the example of the command, and the name of the zip.
   "Won't do" gets saved scans. Under "Promises", say that nothing is kept, in the words that Stage 3
   proved. LIMITS.md: the clipboard.
4. Make the two pictures of the demo again.
5. NOW.md: V4 to V6 are done, with what is open.
6. A trial of the release with workflow_dispatch: checksum, attestation, Defender, and the start test.
   WebView2 may have been updated since v0.2.0, so measure its connections again as in Stage 6 of V3.
7. When Charlie says so, and not before: merge, tag v0.3.0, publish the draft, and check the
   published zip and the public demo.
8. The test with a second person, with v0.3.0, if somebody has time. It can be over a call with a
   shared screen. What stops them is fixed in v0.3.1.
9. After that, and only when Charlie says so: scripts/winget gets v0.3.0 and the checksum of the
   published zip, and the request goes to microsoft/winget-pkgs. Only Charlie can accept Microsoft's
   contributor agreement.

Verify: the full check set; CI green; the published zip passes the checksum and
`gh attestation verify`; the demo has all three features. Report anything that was skipped and why.
```

## Stage 4 Report

**Done, except for items 7 to 9, which wait for Charlie's word. Nothing is merged, tagged or published. The trial `v0.3.0-rc.1` is a draft that only Charlie can see.**

**1. The full check set from a fresh clone** of the trial commit (`9454a6f`): format, clippy and `cargo deny check` pass for both workspaces, and the WebAssembly build and the demo build too. All tests pass: 157 and 15 with Rust, and 24 with `node --test`. After that clone, only this report changed.

**2. Version 0.3.0** in both workspaces, and in all three lock files. In those, only our own 16 entries changed.

**3. The documents**
- **`README.md`:** the three features, the name of the zip, and "Saved scans" under "Won't do". The example of the command had a label since V4.
- **Promises:** "Nothing is kept. There are no saved scans and no history. What was read is gone when the program closes." **"What was read stays on your PC" is gone,** because Stage 3 found that it is not true after a crash of WebView2. Now it says "Our code sends nothing", and the crash is listed with the other two things about WebView2.
- **`LIMITS.md`:** Windows' clipboard history. The crash came in with Stage 3.
- **`PLAN.md`:** one line in the table of promises, about keeping nothing and how that was checked.

**4. The two pictures** show the line with the biggest day. That line moved everything down, so the old size cut a line of text in half. They are 856 pixels high now and not 880. Their descriptions say 120.0 GB, as the pictures do. The made-up disk goes by the current time, so this number is another one whenever they are made again.

**5. `NOW.md`** has V4 to V6 as done, and what is open.

**6. The trial of the release**
- All of CI ran first and is green, with the browser test in Firefox and Chrome. Fuzzing is green too.
- **Start test** on GitHub's Windows: the window read that PC's C: and had the answer after 32 s. Without WebView2, the message came at once.
- **Downloaded again:** the checksum is right, `gh attestation verify` passes and names the trial commit, and Defender finds nothing. The zip has 131 files and 3.2 MB, as before. The window from it starts and closes here.
- **WebView2 was not updated** since Stage 2 (159.0.4402.55). Its connections were measured with two times 8 windows that nobody clicked in, for 10 minutes each, the second time with the program of the trial: none made a connection. This looks at the open TCP connections about once a second, so a very short one could be missed. No window in this test had read a drive.

**7. The release, 8. the second person, 9. winget: not done.** Items 7 and 9 need Charlie's word, and item 8 needs a person with time. `scripts/winget` still has v0.2.0, because it needs the checksum of the published zip.

**Verify:** see items 1 and 6. **Skipped:** the published zip and the public demo can't be checked before they are published. `/verify` passes its build and lint checks, and then runs into its time limit, because `browser.test.mjs` never ends on this computer without `DRIVERS` (see the reports of V4). CI ran that test. A real screen reader, a phone and Safari were not tried. The temporary branch for the trial is deleted.

**CI of Stage 3** (`3605019`): CI and fuzzing are green. The CI result of this commit is not in here, but the trial commit has the same code.

**Afterwards, on Charlie's word (item 7):** merged as `9e57163`, tagged, and v0.3.0 is published since 2026-12-20. Its public zip is the same as the checked draft, passes its checksum and `gh attestation verify`, and Defender finds nothing. `whatfilled.exe` from it says 0.3.0; the window from it was not opened. The public demo loads and its page has the code for the biggest day, but it was only fetched, not tried in a browser. CI and fuzzing on the Stage 4 commit (`4ab2780`) and on the merge are green. `scripts/winget` has v0.3.0 and the checksum of the published zip, and `winget validate` accepts it. Still open: item 8, the second person, and the request to winget from item 9.

---

# After These Stages
- The window says what filled the drive in known words, on which day, and the answer can be shown to somebody who can help.
- **Then no new features until people have used it.** First the second person, then winget, then SignPath Foundation.
- Before applying to SignPath, ask them about Microsoft's `WebView2LoaderStatic.lib`, which is built into the window. Their terms allow no closed-source parts except "System Libraries".
- Not planned any more: saved scans. Still deferred: the USN journal and the backup checker (see `PLAN.md`).
