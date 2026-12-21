charlie

# WhatFilled — v1 3/3: Window, Live Demo and Launch
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` first, then `PLAN.md`. V2 shipped `v0.1.0`: `whatfilled C: --since 7d` gets the whole list through `read_drive` in `crates/helper`, and `crates/arrivals` turns it into the two answers. **It is only a command**: nobody can look around in the answer, a double click on `whatfilled.exe` opens a window that closes at once, and the WebAssembly builds compile but nothing has ever run them. This log is 3 of the v1 set (V1 parser → V2 command line and first release → V3 window, live demo and launch).

**The window = a treemap of the whole drive with a time slider. Dragging the slider lights up what arrived in that period. The demo = the same page in a browser, where the real parser reads a made-up disk.**

This log builds only that page, the two ways to run it, release `v0.2.0` and the winget package. It does **not** build saved scans, the USN journal, a search, an export, settings, code signing or anything that changes files. Those are under "Later, maybe" and "Won't do" in `PLAN.md`.

## Decisions
Proposed by Claude, approved by Charlie on 2026-12-19.

- **Riskiest first:** Stage 1 tries Tauri with the real helper before anything is built on it. If it fails there, the demo still goes ahead and the window is discussed again.
- **The demo comes before the window.** Both use the same page, and the page is quicker to build in a browser without an admin prompt. If time runs out, the demo can stand on its own. `PLAN.md` says what to cut: winget first, then the window.
- **A second workspace, `ui/`,** with its own `Cargo.lock` and `deny.toml`, as fuzzing has its own lock file. Stable Tauri 2.13.1 puts 202 crates into the program, where we have 2 from outside today. Some have licences other than MIT (five are MPL-2.0), and five names come in two versions. Our rules allow neither. This way the command, the helper and the parser keep the strict rules, and nothing from Tauri can get into the program that runs as admin.
- **Tauri 2, not 3.** Version 3 is an alpha.
- **All thinking in Rust, only drawing in the page.** `crates/view` in the main workspace works out the timeline and the treemap, without dependencies, and is tested like the rest. The page asks and draws. It never gets the whole list, which has 1.85 million files and folders on Charlie's drive.
- **Plain HTML, CSS and JavaScript:** no framework, no npm packages, no build step for the page. Nothing is loaded from another site.
- **The period has two ends.** The command only knows "since". The slider can also show a week in the past, so `Period` in `crates/arrivals` gets an end. NTFS keeps only the **last** change of a file, so for a period in the past, "may have grown" misses files that changed again later. The page and `LIMITS.md` have to say so.
- **The two answers stay apart:** different colours, a pattern as well so that colour is not needed to tell them apart, separate lists, and never one number.
- **Look:** quiet and flat, follows light and dark mode, no gradients, no animation that is only decoration. There is no `DESIGN.md` here, so Stage 4 proposes the look and Charlie decides.
- **What the page may do in the window:** ask for a drive to be read, ask for a view, and show a file in Explorer. It names a file by its position in the list, never by a path, so text from the drive can't become a command. Names are put on the page as text only, never as HTML.
- **Show in Explorer selects the file. It never opens or runs it.**
- **Promises that the window endangers:** WebView2 keeps a folder of its own on the disk, and may connect to Microsoft. "It never changes the drive it looks at" in the README is then not true as written. Stage 1 measures both, and the README says what is true. No claim of "offline" without a traffic capture.
- **Names in the download:** `whatfilled-window.exe`, next to `whatfilled.exe` and `whatfilled-helper.exe`. Windows ignores capitals in names, so `WhatFilled.exe` can't be in the same folder as the command.
- **The demo is at GitHub Pages** of this repo, so that the portfolio can link to it or embed it. No tracking of ours.
- **Privacy:** as in V2. Nothing read from a real drive is committed or pasted into a report, and that includes screenshots. Pictures show the made-up disk only. Charlie looks at the window on the real drive, and Claude gets numbers.
- Large system: eight stages.

---

## Before Stage 1 (Charlie, once)
- Review the decisions above. The ones that are hardest to change later are the second workspace, GitHub Pages, and the two ends of the period.
- Create `updatelog/v3` from `main`.
- Ask somebody who has never seen WhatFilled whether they will try it on their own PC in Stage 8. `PLAN.md` has this as the check for V3, and it can't be arranged on the last day.

Stages 1, 6, 7 and 8 need Charlie for an admin prompt. Stage 5 needs GitHub Pages to be switched on. Publishing in Stages 5 and 8, and the winget request, wait for Charlie's word.

---

# Stage 1 — Try Tauri With the Real Helper

```
Find out whether Tauri fits before building on it. The result is a window with one button and
one number, and a list of measurements.

1. Create the workspace ui/ with its own Cargo.lock, deny.toml and lint settings, and ui/app
   (program whatfilled-window) with stable Tauri 2. Turn off every default feature that is not
   needed. The main workspace and its deny.toml stay as they are.
2. ui/deny.toml: allow only the licences that really occur, each with its reason, and list the
   duplicate versions one by one. Add the direct dependencies to DEPENDENCIES.md. Say in there how
   many crates come along, and what MPL-2.0 asks of us when we ship a program.
3. The button calls whatfilled_helper::read_drive for C: on a thread of its own, so that the
   window keeps responding. The page shows the number of files and the total, nothing else.
4. .cargo/config.toml applies here too: the C runtime is built in, and DLLs load from System32
   only. Check that WebView2 still starts with that. Do not weaken it for the helper.
5. Lock the page down from the start: a content security policy that allows only our own files,
   and Tauri permissions for our own commands only.
6. Measure on Charlie's PC, with a release build:
   - time from double click to a usable window, and the size of the program
   - most memory of the window, of all its WebView2 processes and of the helper, together
   - every file and folder that appears on the disk, and whether it can go to a temporary folder
     that is removed when the window closes
   - every connection that the window and its WebView2 processes make, from start to 10 minutes
     after it, and which of them can be switched off in a supported way
7. Start it on a Windows without WebView2, and find out what the user sees. It must be a clear
   message and not silence.

Stop and talk to Charlie if WebView2 does not work with the System32 rule, if everything together
needs more than 1.2 GB, or if it makes connections that can't be explained.

Verify: the full check set for the main workspace (cargo fmt --check; cargo clippy --all-targets --
-D warnings; cargo test; the wasm32 build; cargo deny check) and the same for ui/, also in CI; the
main Cargo.lock has no new package. Report every measurement, and the list of connections and files.
```

## Stage 1 Report

**Done by Claude. Charlie accepted the admin prompt for the measurement on C:. Tauri fits, but one of the three reasons to stop came up: WebView2 makes a connection that can't be explained. Charlie decided to go on (see 6).**

**1. The workspace** is `ui/`, with its own `Cargo.lock` and `deny.toml`, and `ui/app` (`whatfilled-window.exe`) on Tauri 2.13.1. Of Tauri's features only `wry` (the window) and `custom-protocol` (the page is inside the program) are on. The page is in `ui/page`, so that the demo can use it too. The icon is a stand-in until Stage 4. The main `Cargo.lock` and `deny.toml` are unchanged.

**2. Dependencies:** 199 crates from others, about 120 of them as code in the program and the rest only while building. Licences beside MIT: Apache-2.0, Unicode-3.0, Zlib, and MPL-2.0 for five crates, which are listed by name. Five names come in two versions, also listed by name. `DEPENDENCIES.md` says what MPL-2.0 asks for.

**3. The button** calls `read_drive` on a thread of its own, and the page shows the number of files and the total.

**4. The System32 rule** works with WebView2, unchanged. The finished program has the flag in it (`DependentLoadFlags` 0x800), and needs no DLL that isn't part of Windows.

**5. The page is locked down:** the content security policy allows our own files and calls to our own program, the page can call one command and nothing of Tauri's, and other addresses, new windows and downloads are refused.

**6. Measured on Charlie's PC** (release build, 8.0 MB)

| | |
|---|---|
| From start to a usable button | 0.5 to 0.6 s, the first time 1.0 to 1.8 s |
| Memory while idle, with WebView2's 6 processes | 144 MB private |
| C: from the click to the answer, with the prompt | 28 s |
| Most memory while reading, everything together | 833 MB private (working sets: 1,016 MB, which counts shared memory more than once) |
| Most of each | helper 404 MB, window 362 MB, WebView2 143 MB |
| The window stopped responding | never, in 210 samples |

- **Files:** WebView2 writes about 130 files (7 MB) into the folder that we give it. That is now a folder of its own among the temporary files, removed when the window closes. After a crash, the next window removes it, but never that of a window that is still open. Both were tried. Beside that folder, a watch on the user's `AppData` and on `ProgramData` found no file of the window's. Places that only an admin can watch were not checked, such as the list of started programs that Windows keeps in `C:\Windows\Prefetch`.
- **Connections:** our own code makes none, but WebView2 does, all to Microsoft. Eight windows were recorded for 9 to 11 minutes each, none of which had read a drive.

| When | To | What | Can it be switched off? |
|---|---|---|---|
| At the start | `config.edge.skype.com` | Settings for Edge | With `--disable-background-networking` |
| After 1 minute, about 10 requests | `edge.microsoft.com` | Updates of WebView2's components | With `--disable-component-update` as well |
| In 3 of the 8 windows, after 98 or about 469 seconds | `40.99.226.114` and `40.99.164.242` | **Unexplained.** The certificate is for `outlook.com`, `*.office.com` and others of Microsoft's | Not with those two |

  - Microsoft advises against such switches in finished programs, and documents no other way for these connections. They are not set. With both, one window made neither of the first two connections in 10 minutes.
  - The unexplained one comes from WebView2's main process and is not in its own network log. Its server name, its cause and what it sends are not known. A last try with four windows did not catch it.
  - Connections after a drive was read were not recorded.
  - **Charlie decided on 2026-12-19 to go on.** The demo doesn't need Tauri. This has to be settled in Stage 6, and until then nothing may call the window "offline".

**7. Without WebView2** Tauri shows a message after less than half a second: "Could not find the WebView2 Runtime", with the address to get it. After OK the program ends with exit code 1. The message has the title "Error" and not our name. This was tried by pointing WebView2 to an empty folder, not on a Windows that really lacks it: Windows Home has no Sandbox. Stage 7 tries that in the release workflow.

**Tests:** 2 new ones, for the temporary folder and for which addresses the page may open.

**Verify (local):** for both workspaces, format, clippy, all tests and `cargo deny check` pass, and so does the wasm32 build of the main one. CI checks `ui/` with two new jobs. The CI result of this commit is added with Stage 2.

---

# Stage 2 — The Timeline and the Treemap, as Pure Logic

```
Work out everything that the page will draw, without any page.

1. crates/arrivals: give Period an end that is separate from "now". The command keeps its answers:
   its tests must pass unchanged, except for how they build a Period. For "may have grown" with an
   end in the past, document that only the last change of a file is known.
2. Create crates/view: no dependencies but our own crates, no unsafe code, the same lints against
   panics, and it builds for wasm32. It takes a Listing once, prepares what it needs, and then
   answers:
   - Timeline: bytes and files that arrived per day, by the user's own days. The caller passes in
     where each day starts, because this crate can't ask Windows or the browser.
   - Treemap: for a folder, a period and a size in pixels, the rectangles to draw. Each has its
     position in the list, its size on disk, how much of it arrived in the period, and whether it
     holds files that may have grown. Files too small to see are put together in one block per
     folder that says how many they are.
   - Details of one block: path, size, dates, number of files.
   - The two answers for a period, from crates/arrivals and not worked out a second time.
3. Sizes add up: the blocks in a folder make up the folder, and the lit parts make up the total of
   "arrived". Files with several names count once, where crates/arrivals puts them. NTFS's own files
   and files in an unknown location have blocks too.
4. Speed: on a list as large as Charlie's C:, a new period must take under 50 ms, so that the map
   can follow the slider. `arrived` takes up to 0.4 s today. Prepare once, and don't go through all
   files for each step. Measure it with a made-up list of 2 million entries, and the memory too.
5. Untrusted input: folders inside each other thousands deep, sizes that overflow, dates of zero
   and in the future, a window of 0 by 0 pixels. No panic and no endless loop.

Verify: the full check set; tests that the sums agree with crates/arrivals for many periods; the
wasm32 build. Report the time per step, the time to prepare and the extra memory.
```

## Stage 2 Report

**Done by Claude. With 2 million files and folders, a new period takes at most 35 ms for the map. The limit was 50 ms.**

**1. Periods with an end:** `Period` has `from`, `until` and `now`, and the command uses `Period::since`. Its tests pass unchanged, apart from how they build a period. The documentation of `may_have_grown` says that for a period in the past, files that changed again later are missing, and that nothing shows which ones those are.

**2. `crates/view`** has no dependencies but our own crates and no unsafe code, and builds for wasm32. `View` takes a `Listing` once and then answers:
- `timeline`: files and bytes per day. The caller says when each day starts, so days of 23 and 25 hours work.
- `layout`: the blocks for a folder and a size in pixels. It does not depend on the period, so blocks stay where they are while the slider moves.
- `light`: for each block, how much arrived in a period, and a mark if a large file in it may have grown. The mark is never a size.
- `details`: paths, size on disk, number of files and dates. The size of the contents, which can differ, is not in it.
- The two answers, passed on from `crates/arrivals`.

Blocks under 40 square pixels are put together in one block per folder. Empty files have no block of their own, but count as files of their folder.

**3. Sums:** tested for 98 periods on a made-up drive. The lit parts add up to "arrived", and the blocks in each folder to that folder. Files with several names count once, where `crates/arrivals` puts them. NTFS's own files and files in an unknown location are two groups of their own.

**4. Speed** (release build, made-up list, 1920 x 1080 pixels with 22,820 blocks, longest of several tries)

| | Files in the period | Map and total | Both answers as lists |
|---|---|---|---|
| 7 days of 1000 | 12,250 | 1 ms | 115 ms |
| 30 days | 52,432 | 3 ms | 235 ms |
| A quarter, in the middle | 438,156 | 15 ms | 700 ms |
| Half | 874,387 | 35 ms | 1,028 ms |
| All | 1,750,000 | 9 ms | 1,660 ms |

- Preparing takes 1.3 s once, the timeline 10 ms, and the blocks for a new folder or window size 64 ms.
- Memory: 101 MB beside the list's 283 MB, and 162 MB for a moment while preparing.
- **The lists are too slow for every step of the slider.** The page should ask for them when the slider rests.
- To repeat this: `cargo run --release -p whatfilled-view --example speed`.

**Not in the plan:** the lists took 16 s for the whole made-up drive, because the places in "arrived" were looked up from every file. They are now worked out folder by folder. The old and the new code gave the same places in 2,000 periods on 400 random drives. That comparison was made once and is not in the repo, because it needed the old code.

**5. Untrusted input:** folders 20,000 deep, sizes and dates up to the largest number, dates of zero and in the future, periods that end before they start, days in the wrong order, and canvases of 0, negative, infinite and no number at all. No panic and no endless loop. One thing is required, and the parser and the helper's reader both make sure of it: no folder is inside itself.

**Tests:** 11 new ones, 2 for `crates/arrivals` and 9 for `crates/view`.

**The CI result of Stage 1** (`e24fc81`): CI, with the two new jobs for `ui/`, and fuzzing were green.

**Verify (local):** format, clippy, all tests, the wasm32 build and `cargo deny check` pass for the main workspace, and the checks of `ui/` too. Nothing has run the WebAssembly yet. The CI result of this commit is added with Stage 3.

---

# Stage 3 — The Made-Up Disk, in a Browser

```
Run the real parser in a browser for the first time.

1. Make a crate that builds an NTFS volume in memory: boot sector, MFT and nothing else, because
   the list never reads contents. It can say that it is a 500 GB disk and still be a few
   megabytes. Start from the builders in crates/ntfs/tests/common/build.rs, and share them instead
   of copying them.
2. What is on it: a few thousand files of a person who does not exist, with a story that the
   demo can tell. For example: a game that was installed, videos copied from a phone, an
   app that updates itself, a virtual disk that may have grown, and an unzipped folder whose
   created dates are old. No names of real people, and no names of real products that could look
   like an accusation.
3. Dates count back from the moment the page opens, so "the last 7 days" always shows something.
4. Create ui/bridge: the questions and answers between the page and crates/view, as JSON, in one
   place for both the browser and the window. Every question is checked, because the page counts as
   untrusted.
5. Create ui/demo: the parser, crates/view and the made-up disk as WebAssembly, with wasm-bindgen.
   Its command line tool must have the same version as the crate, and is pinned in CI.
6. A test page without any design that shows the total and the two answers as text.

Verify: the full check set for both workspaces; a test that the made-up disk has no unreadable
record and gives the expected two answers; the same answers from the WebAssembly, run with
`node --test`, in CI. Report the size of the download and the time until the answer is there.
```

## Stage 3 Report

**Done by Claude. The real parser runs in a browser, on a made-up disk, and gives exactly the same answers there as without WebAssembly.**

**1. The volume in memory** is made by a new crate, `crates/made-up`, without dependencies. The builders from the parser's tests moved there, and the tests of the parser and the helper and the fuzzer's seeds now use them from there. Nothing was copied, and the parser still has no runtime dependency. The volume holds a boot sector and the MFT, says that it has 500 GB, and takes less than 6 MB.

**2. What is on it:** 4,333 files with 396.4 GB, of Alex, who does not exist. In the last 7 days 115.9 GB arrived in 599 files:

| | When |
|---|---|
| A game was installed, 58.9 GB in its data folder | 5 days ago |
| Videos were copied from a phone, 38.7 GB | 3 days ago |
| Old photos were unzipped, 16.3 GB, with created dates of about ten years ago | 2 days ago |
| An app updated itself, 0.7 GB, and keeps its seven older versions | yesterday |

Four large files may have grown: a virtual disk of 84.3 GB, two of Windows' own files, and a mail archive. There are also 60 files with two names and NTFS's own files. The names of the games and apps are invented, and a web search found no product with any of them.

**3. Dates** count back from the moment the page opens. A test checks the story at two moments more than three years apart.

**4. `ui/bridge`** has the questions and answers as JSON, for the demo and the window. There are six: the drive, the timeline, the map, its light, the two lists, and details. Dates are milliseconds since 1970, as JavaScript has them. Unknown questions and fields, wrong types, positions that do not exist and questions over 1 MB give an error. Names from the drive are passed on unchanged, so Stage 4 has to show them safely.

**5. `ui/demo`** is the WebAssembly. `node ui/demo/build.mjs` builds it, and refuses to run if the `wasm-bindgen` program is not the same version as the crate (0.2.130). CI installs that version.

**6. The test page** is `ui/demo/test.html`, with the total and both answers as text. It was opened in Edge, without a visible window. Other browsers come in Stage 5.

**Measured**

| | |
|---|---|
| Download | 126 KB of WebAssembly and 2.5 KB of JavaScript, compressed (462 KB and 8.6 KB as files) |
| Loading it in Edge, from this PC | 22 ms |
| Making the disk and reading it | 152 ms |
| The first answers | 14 ms |

The times are from a single run.

**Tests:** 10 new ones in Rust and 2 with `node --test`. One set of 10 questions is asked both with and without WebAssembly, and both must give what is in `ui/demo/tests/answers.json`.

**The CI result of Stage 2** (`b22fa24`): CI and fuzzing were green.

**Verify (local):** format, clippy, all tests and `cargo deny check` pass for both workspaces, and the wasm32 builds and `node --test` too. The CI result of this commit, with a new job for the demo, is added with Stage 4.

---

# Stage 4 — The Page

```
Build the page on the made-up disk. This is what people will judge WhatFilled by.

1. Before building: show Charlie two different looks as simple pictures or pages with the
   made-up disk, in light and dark, and let Charlie choose. Then write the choice down in
   docs/design.md, short.
2. Parts of the page:
   - The answer in one line, such as "48.6 GB arrived in the last 7 days".
   - The treemap. What arrived is lit, the rest is quiet. A block of which a part arrived shows
     how much. Large files that may have grown have their own mark, not the colour of arrived.
   - The time slider with the bytes per day behind it, two handles, and buttons for 24 hours, 7 days
     and 30 days. It says that deleted files are missing, so old days look smaller than they were.
   - The two answers as lists, with the same sentences as the command: arrived is not growth, and
     growth can't be measured.
   - Details of the chosen block: path, size, dates. Going into a folder and back out.
3. Everything works with the keyboard and a screen reader. The treemap is a picture, so the lists
   have to carry the same answer. Respect the settings for less motion and high contrast.
4. Names from the drive go in as text only. Test with names that contain HTML, marks that turn the
   text direction, line breaks and 255 characters.
5. It works from 360 pixels wide, for the demo on a phone, and at 200% zoom.
6. Use the words of the command. If both need the same text or number format, they must agree, and a
   test checks it.

Verify: the full check set; `node --test` for the page's own logic; walk through it in a browser
with mouse, keyboard only, dark mode, 360 pixels and 200% zoom; nothing in the console. Report
the time from moving the slider to the new picture, and what Charlie chose.
```

## Stage 4 Report

**Done by Claude, and the look was chosen by Charlie. The page is complete on the made-up disk. The new picture is there one frame after the slider moves.**

**1. The look.** Charlie saw two, with the made-up disk, in light and dark: "Daylight" (a large answer, the map over the full width, grey blocks, orange for arrived, blue stripes for may have grown) and "Floor plan" (lists beside the map, outlines, violet and green). **Charlie chose Daylight.** It is written down in `docs/design.md`.

**2. The parts** are in `ui/page`, as plain modules:
- **The answer**, such as "115.9 GB arrived in the last 7 days".
- **The map.** What arrived is filled from the bottom, as high as its part of the block. May have grown has stripes and a border.
- **The slider** has two handles, the bytes per day behind it, and the buttons for 24 hours, 7 days and 30 days. It shows 90 days, 1 year or 5 years. A click on a bar chooses its days. Below it stands that deleted files are missing.
- **The lists** have the command's sentences. They start with 8 lines, and the rest comes after a click. For a period in the past, the page says that files that changed again later are missing.
- **The details** have the path, size, dates, and what arrived in the period. A button or a double click goes into a folder, and the path above the map goes back out.

**3. Keyboard and screen readers.** The map works with the arrow keys, Enter and Escape, and the handles are normal sliders that say their date. Windows' contrast themes and the setting for more contrast have their own colours. There is no animation, so nothing has to change for less motion. **Not tested: a real screen reader.** That should happen before the release.

**4. Names** are only put in as text. The page was opened with names that contain HTML, a script, marks that turn the direction, line breaks, 255 characters, and Arabic and Japanese. Nothing ran, and nothing left its place. A test makes sure that the page's files never use the ways to add HTML.

**5. Narrow screens.** At 360 and 320 pixels and at 200% zoom, nothing has to be scrolled sideways.

**6. The same words as the command.** `crates/cli/tests/words.txt` has examples of sizes, numbers, dates, names and sentences. Both the command and the page are tested with it. **It found a difference at once:** for 2.5 KB, the command writes 2 KB and the page wrote 3 KB, because JavaScript rounds halves up. The page now rounds like the command.

**Found while walking through it, and fixed:** choosing a folder covered what is in it, titles were cut off in low blocks, the stripes had another colour than their key in contrast themes, and a new window size forgot the chosen block.

**Measured** in Edge, without a visible window, with the demo: from moving the slider to the new picture 17 ms in the middle of 60 tries, which is one frame, and 63 ms at worst in the last run. This is for 4,333 files. The window on a real drive is measured in Stage 6.

**Also changed:** the test page of Stage 3 is gone, because the demo now has the real page. The window still has only its button from Stage 1, in `ui/page/start.js`. It was compiled with the new page, but not opened.

**Verify (local):** format, clippy, all tests (138 and 9) and `cargo deny check` pass for both workspaces, and the wasm32 build and 12 tests with `node --test` too. The walk in Edge was with mouse, keyboard only, light, dark, a contrast theme, 360 pixels and 200% zoom, and the console stayed empty. The walk was done by a script, with Claude looking at the pictures.

**The CI result of Stage 3** (`32deb51`): CI, with the new job for the demo, and fuzzing were green. The CI result of this commit is added with Stage 5.

---

# Stage 5 — The Live Demo

```
Put the demo where a stranger can open it.

1. Say at the top of the demo that the disk is made up, that this is the real parser running in the
   browser, and that nothing leaves the page. Link to the download and the source.
2. .github/workflows/pages.yml: builds and publishes from main only, with actions pinned to commit
   hashes, the least permissions for each job, and only after CI passes.
3. It also works inside another page, for the portfolio, and with the repo's name in the address.
   Say in docs/ how to embed it.
4. If WebAssembly or JavaScript is missing or fails, show a sentence and a picture, not an empty
   page.
5. When Charlie says so, and not before: switch GitHub Pages on, publish, and set the address as
   the repo's homepage.

Verify: the full check set; the published page in Chrome, Edge and Firefox, and on a phone; its
network tab shows no other site. Report the size, the time until the first picture and
anything that was not tried.
```

## Stage 5 Report

**Done by Claude, except for publishing. The demo is ready and works in Edge, Chrome and Firefox on this PC. It is not online: GitHub Pages is off, and waits for Charlie's word.**

**1. What it says at the top:** the disk is made up, the real parser reads it in the browser, and nothing leaves the page. Beside it are links to the download and the source. The page's own rules (a Content-Security-Policy) also forbid the browser to load anything from another site or to send anything there.

**2. `.github/workflows/pages.yml`** runs on `main` only. It runs all of CI first, then builds, then publishes. Only the last job may change the published page. All actions are pinned. `upload-pages-artifact` is 5.0.0 and not 5.0.1, which was two days old. The workflow does nothing until the repository variable `PUBLISH_DEMO` is `true`, so that merging this branch does not publish by accident. **The workflow has not run yet**, because that needs `main`.

**3. In another page:** `docs/demo.md` has the line to copy. It uses `sandbox`, so the demo can't touch the page around it. The test takes that line from the document and opens it. The demo also works in a folder with the repo's name, as GitHub Pages serves it.

**4. If it can't run:** the page starts with a sentence and a picture of the demo, for light or dark mode, and the demo takes their place. Tested without the script, and with a WebAssembly part that fails.

**5. Switching it on** needs three things, after the merge and Charlie's word: Pages set to "GitHub Actions", the variable, and the address as the repo's homepage.

**Measured**

| | |
|---|---|
| Download | 142 KB compressed, and one picture of 109 or 114 KB |
| First picture, Edge, from this PC | 0.1 s |
| The map, Edge, from this PC | 0.1 s |
| First picture at 1.6 Mbit/s with a delay of 150 ms | 0.5 s |
| The map at that speed, with files that were not compressed | 3.9 s |

Each is from one run. GitHub compresses the files, so it should be quicker there.

**A new test, `ui/demo/tests/browser.test.mjs`,** opens the demo in Firefox and Chrome: the two answers, the slider, going into a folder, inside another page, and the picture if it can't run. It also checks that nothing was loaded from another site. It passed here in Firefox 162 and Chrome 159, and is now part of CI. Firefox was not installed on this PC for that. Mozilla's signed build was unpacked into a temporary folder and deleted again.

**Not tried:**
- The published page, in any browser, because there is none yet.
- A real phone. A phone's size was tried in Edge, at 360 and 320 pixels.
- Safari. Browsers from before about the middle of 2024 may not show the colours.

**Verify (local):** format, clippy, all tests (138 and 9) and `cargo deny check` pass for both workspaces, and the 12 tests with `node --test` and the 8 steps in the two browsers too.

**The CI result of Stage 4** (`66f6384`): CI and fuzzing were green. The CI result of this commit is added with Stage 6.

---

# Stage 6 — The Window on a Real Drive

```
Join the page from Stage 4 and the window from Stage 1.

1. Start screen: the drives that can be read, with C: first. Drives that can't be read say why.
   Before the admin prompt, say that it comes, why, and that the name is "Unknown publisher".
2. Progress: the helper sends how far it is while it reads, with a new version of the message
   (crates/helper/src/message.rs). The window shows it, and the command shows it too when its
   output is a terminal. If the window is closed or the user cancels, the helper notices at the
   next message and stops. The helper program stays short enough to read in one sitting.
3. Every error of HelperError gets a sentence and something to do next, in the window. Declining
   the prompt goes back to the start screen.
4. "Show in Explorer" for the chosen block, through the Windows call that selects a file and not
   through a command line. If the file is gone by now, say so.
5. A new scan replaces the old one, and frees its memory first.
6. Apply what Stage 1 found about files on the disk and connections.
   Settle the connection that Stage 1 could not explain: find its server name with a recording as
   admin, also after a drive was read. Charlie decides whether the window can ship with it.
7. Real size: on Charlie's C:, the map follows the slider, and going into folders feels immediate.
8. Charlie uses it on C: and says whether it answers the question, and what is confusing. Fix that.

Verify: the full check set; every error shown once on purpose; no helper left running after
closing the window halfway; the two answers are the same as the command gives for the same period.
Report times and most memory, beside those of Stage 1. No names and no screenshots of the real drive.
```

## Stage 6 Report

**Done by Claude. Charlie accepted the admin prompts, used the window on C:, and decided about the connections. It answers the question. One thing was hard to find, and is fixed (see 8).**

**1. Start screen:** the drives, with C: first. One that can't be read has its button switched off and the reason beside it. Below, it says that Windows will ask for admin rights, why, and that the name is "Unknown publisher".

**2. Progress:** the helper sends how far it is ten times a second, in version 2 of the message. The numbers must go up, so a damaged helper can't keep the window waiting forever. The window shows a bar and a Cancel button. The command shows a percentage if its output is a terminal. That was compiled and its text tested, but nobody has watched it in a real terminal yet. If nobody wants the list any more, the helper's next message fails and it stops. Its own file is 111 lines, 14 more than before.

**3. Errors:** the sentences moved from the command into the helper's library, so the window and the command say the same. Each one says what to do next, and a test checks that. Declining goes back to the start screen.

**4. "Show in Explorer"** uses `SHOpenFolderAndSelectItems`. The page sends a position in the list and never a path. Names that Windows would read as something else, such as `..`, `a:b` or a name that ends with a dot, are refused. Tried on a made-up file with a comma, `&`, `%TEMP%` and Japanese in its name: the right file was selected, and nothing was opened. A file that is gone gives "It is not there any more."

**5. A new scan** drops the old one before it starts. A test checks that the old answer is gone while the next drive is read.

**6. Connections**

| To | What | Seen in |
|---|---|---|
| `config.edge.skype.com`, `edge.microsoft.com` and servers for downloads | Settings and updates of WebView2 | every window without switches made some of these |
| `substrate.office.com` | **This is the one that Stage 1 could not explain.** Probably the profile and picture of the Windows account: WebView2's sign-in part, `oneauth.dll`, has this address for them | 3 of 8 windows in Stage 1, 1 of 4 now |

- The name comes from a recording of name lookups, made as admin for 11 minutes. The main process of one window looked it up and then connected to one of its addresses, which answers to that name. That window had read no drive. The window that had read C: did not do it.
- What it sends is not known, because it is encrypted. The recording of the connections themselves gave no result.
- Others have reported the same to Microsoft ([WebView2Feedback 5760](https://github.com/MicrosoftEdge/WebView2Feedback/issues/5760)). There is no documented way to switch it off.
- **Charlie decided on 2026-12-19 to ship the window with switches** against all of them. Most are undocumented, and Microsoft advises against such switches in finished programs. Two times 8 windows with them, the second time the finished program, made no connection at all in 10 minutes each. With the rate of the unexplained one before (4 of 12 windows), 16 quiet windows would be unlikely by chance.
- Not tested: a window with the switches that has read a drive (that comes with the trial release in Stage 7), and one that is clicked in for a long time. Another developer saw that connection start after a click.
- WebView2 also asks the local network for a proxy (`wpad`). That stays.
- `LIMITS.md` and `PLAN.md` say all this, and that the window is never called "offline".
- Files on the disk are as in Stage 1: about 130 in a temporary folder, gone after closing.

**7. Measured on Charlie's C:** (404.5 GB in 1.5 million files, release build)

| | Stage 1 | Now |
|---|---|---|
| From start to a usable button | 0.5 to 0.6 s, the first time 1.0 to 1.8 s | 0.5 to 0.6 s, the first time 1.0 s |
| Memory while idle | 144 MB private | 151 to 152 MB |
| From the click to the answer, with the prompt | 28 s (only a total) | 23 and 25 s (with the map) |
| Most memory, everything together | 833 MB private, 1,016 MB working sets | 893 MB private, 1,064 MB working sets |
| Most of each | helper 404, window 362, WebView2 143 MB | helper 406, window 525, WebView2 276 MB |
| The window stopped responding | never, in 210 samples | never, in 302 samples |

| On the real drive | Median | Worst |
|---|---|---|
| Slider to the next picture, 60 steps | 17 ms | 20 ms |
| Going into a folder, 6 folders | 39 ms | 47 ms |
| The two lists, after the slider rests | 52 ms for a day | 386 ms for 8 years |

**The same answer as the command,** for the time since 2026-12-12: 59.4 GB in 219,842 files in the window, and 59.4 GB in 219,850 files in the command, which read the drive a minute later. All 13 places and files that the command listed are in the window with the same size, and both found 17 large files that may have grown.

**Closing halfway:** the window was gone after 0.8 s and the helper after 1.5 s.

**8. Charlie's trial:** it told Charlie what filled the drive, and the rest looks good. Missing was a way to click into a folder on the map, as TradingView does with sectors. It was there, as a button below the map and as a double click, but nothing on the map showed it. Now **one click on a folder goes into it**. The folder under the mouse is outlined, its title is underlined, and the visible hint says it. Below the map are then the path, the size and "Show in Explorer" of that folder. A click on a file shows the file, with a button to go into its folder. Charlie opened the new version and said that this is it.

**Tests:** 12 more than before in Rust. One starts the real helper as admin and checks that it stops when nobody listens. It can't run here without a prompt, so it runs on CI, and fails there if it has no admin rights. The browser test of the demo now clicks on a folder and a file.

**Not tried:** the errors other than "declined" with a real cause in the window. Each one was shown in Edge, on the window's own page with a stand-in for the helper. A drive that isn't NTFS and a second drive, because this PC only has C:.

**Verify (local):** format, clippy, all tests (146 and 13) and `cargo deny check` pass for both workspaces, and so do the wasm32 build and the 12 tests with `node --test`. The browser test was changed and runs on CI only: Firefox and its driver are no longer on this PC. The same clicks were tried here in Edge.

**The CI result of Stage 5** (`ec441f0`): CI and fuzzing were green, with the demo in Firefox and Chrome. The CI result of this commit is added with Stage 7.

---

# Stage 7 — Release Build and winget Package

```
Put the window in the release, and prepare the package. Do not publish anything yet.

1. scripts/package.ps1 and .github/workflows/release.yml: add whatfilled-window.exe. The licences
   folder covers every crate that ends up in it, with what MPL-2.0 asks for. The script only knows
   MIT today. Version 0.2.0.
2. The helper in the release is still built from the main workspace alone.
3. The start test in the workflow also starts the window, on a Windows that has WebView2, and
   checks the message on one that does not.
4. winget: first try the public v0.1.0 zip with a manifest on this PC. winget can start programs
   through links in a folder of its own, and read_drive looks for the helper beside the program
   that was started. Find out whether it finds the helper there. If not, try
   ArchiveBinariesDependOnPath in the manifest first, and change the code only if that fails. The
   folder that the helper is started from must not be one where another program can put files.
5. Write the manifest for 0.2.0, and check it with `winget validate`. Read the rules of
   microsoft/winget-pkgs for programs that are not signed.
6. A trial release v0.2.0-rc.1 as a draft. Download it and check the checksum, the attestation,
   Defender, the blue window of Windows, and a full run.

Verify: the full check set; the draft passes the checksum and `gh attestation verify`; install, run
and uninstall with winget leave nothing behind but what is reported. Report the size of the zip and
of each program.
```

## Stage 7 Report

**Done by Claude. Charlie answered the admin prompts and clicked through the blue window. `v0.2.0-rc.1` is a draft that only Charlie can see. Nothing is published.**

**1. The package:** `scripts/package.ps1` now also builds `whatfilled-window.exe`, from its own workspace, and all versions are 0.2.0. If the two workspaces have different versions, it stops.

| | Size |
|---|---|
| `whatfilled-window.exe` | 8.4 MB |
| `whatfilled.exe` | 398 KB |
| `whatfilled-helper.exe` | 332 KB |
| The zip, with 131 files | 3.2 MB |

**2. Licences:** one file for each of the 123 crates that end up in the window, with its licence and a link to its source. That link is what MPL-2.0 asks for, and only `option-ext` has that licence. The other four MPL crates that Stage 1 named only run while the window is built. Two crates come without a text. One of them contains Microsoft's `WebView2LoaderStatic.lib`, which has a licence of its own. Its text comes from Microsoft's package 1.0.3800.47, whose file is the same as the one in the crate. If a crate has no licence, the script stops.

**3. The helper** is still built from the main workspace alone, before the window.

**4. The start test** in the release workflow has a new script, `scripts/try-window.ps1`:
- **With WebView2:** on GitHub's Windows the programs run as admin, so there is no prompt. The window started, read that PC's C:, and showed a total and the list of places, 19 to 27 s after the click. This is the first other computer that the window ran on.
- **Without WebView2:** in a Windows Server Core container. The message "Could not find the WebView2 Runtime", with the address to get it, came at once, and the program ended with code 1.

**5. The draft:** `workflow_dispatch` takes a tag now, so a trial needs no public tag. Downloaded again, it passes the checksum and `gh attestation verify`. Defender finds nothing in the zip or the programs. Like every attestation, the one for this trial is in a public log.

**6. The blue window:** a copy of the window with the mark of a download shows it at once when it is started from Explorer. After "More info" and "Run anyway" it starts. For the command it only comes before the admin prompt (Stage 6 of V2).

**7. winget: does it find the helper?**

| How | Started from | The helper |
|---|---|---|
| v0.1.0, as winget does it by itself, for all users | a link in `Program Files\WinGet\Links` | **not found:** "whatfilled-helper.exe is missing" |
| v0.1.0, as winget does it by itself, for one user, without admin | winget made no link here, and put the program's folder on the PATH | not tried on its own, because the first copy was found first |
| v0.2.0-rc.1 with `ArchiveBinariesDependOnPath: true`, for one user | the program's own folder | **found.** The command and the window read C: |

- So the manifest has `ArchiveBinariesDependOnPath`, and the code did not change. The folder with links is shared by all packages, so it would also be the wrong place to start a program as admin from.
- The program's folder is in the user's own `AppData`. Other programs of the same user can write there, as they can in Downloads. That is no worse than with the zip, but no better.
- winget makes no entry in the Start menu. The window starts with `whatfilled-window` in a terminal or with Windows+R.
- **Uninstalling** the clean copy removed the program and its entry in Windows' list, but **left the PATH entry** of its folder behind. That is a known bug of winget with this setting ([winget-cli 6160](https://github.com/microsoft/winget-cli/issues/6160)). The entry points to a folder that is gone, so it does nothing. I took it off Charlie's PATH.
- winget could not uninstall it by name, only by product code (`winget uninstall --product-code CharlieRamus.WhatFilled__DefaultSource`). It only knows names that are in its public list. This can only be tried again once the package is there.

**What went wrong:** my first trial uninstalled by name, which found nothing. That left v0.1.0 in `Program Files` and two entries on the PATH for a while. All of it is removed, and winget's setting is off again. Charlie agreed before each step.

**8. The manifest** is in `scripts/winget`, in format 1.28, which the repo of winget asks for now. `winget validate` accepts it. Its checksum is zeros until v0.2.0 is published. Programs that are not signed are not forbidden, as far as the rules of `microsoft/winget-pkgs` and Microsoft's pages say. But they are scanned, and Microsoft can refuse any package. The manifest names WebView2 as something that has to be installed.

**9. Left over from Stage 6:** the window of the trial release read C: and stayed open for 5 minutes. It made no connection. Nobody clicked in it during that time.

**Found on the way:** the lock file of the fuzzer also has our version, and fuzzing failed on the trial branch until it was updated.

**Verify (local):** format, clippy, all tests (146 and 13) and `cargo deny check` pass for both workspaces. The release workflow ran all of CI before it built. The temporary branch for these trials is deleted.

**The CI result of Stage 6** (`f53d0f1`): CI and fuzzing were green. The test that the real helper stops when nobody listens ran there as admin. The CI result of this commit is added with Stage 8.

---

# Stage 8 — Coherence + Verify

```
Check that the programs, the demo, the documents and the claims agree, then launch.

1. Run the full check set for both workspaces from a fresh clone.
2. Somebody who is not Charlie finds out what filled their own drive, without help. Charlie
   watches and only takes notes. Fix what stopped them. This is also the first second computer, so
   write down the size of the drive, the time and whether the total looks right, but no names.
3. Check every promise in README.md and PLAN.md against the code again: read-only, offline, small,
   little code with admin rights. Correct the ones that the window changed.
4. README: the window first, then the command. Pictures of the made-up disk, a link to the demo, and
   the steps for the download. Use the safe claim from PLAN.md, and never "first" or "only".
   LIMITS.md: periods in the past, and what else was found.
5. Update NOW.md: move the window and the demo into the working list, record open problems, and say
   that v1 is complete.
6. When Charlie says so, and not before: merge, tag v0.2.0, publish the draft, and check the
   published zip.
7. After that, and again only when Charlie says so: send the manifest to microsoft/winget-pkgs. The
   request is public, under Charlie's account, and Microsoft asks for a contributor agreement that
   only Charlie can accept.

Verify: the full check set; CI green; the published zip passes the checksum and
`gh attestation verify`; the demo works and links to the release. Report anything that was skipped
and why.
```

## Stage 8 Report

**Done by Claude, except for item 2, which Charlie put off, and items 6 and 7, which wait for Charlie's word. Nothing is published: no merge, no tag, no release, no demo page, no request to winget.**

**1. The full check set from a fresh clone** of `0b19517`:

| | Main workspace | `ui` |
|---|---|---|
| Format and clippy | pass | pass |
| Rust tests | 146 pass | 13 pass |
| `cargo deny check` | pass | pass |
| Other | WebAssembly build and the fuzzer's seeds | the demo builds, and the 12 tests of the demo and the page pass |

The changes of this stage came after that clone. For them, format, clippy, the 33 tests of the helper and the 10 of the page ran again, and CI runs everything on this commit.

**2. The test with a second person: not done.** Charlie put it off. It is the first point under "Next" in `NOW.md`, before publishing. So it is not shown yet that somebody else finds the answer without help, and no other person's computer was tried. The only other computers so far are GitHub's.

**3. The promises against the code:**

| Promise | Result |
|---|---|
| Read-only | The helper opens the drive for reading only, and nothing in our code changes a user's file. But the README said "It never changes the drive it looks at", and the window said "It changes nothing on the drive". **That was no longer exact:** WebView2 needs a folder for temporary files, which is on C: for most people. Both now say that your files are never changed, and the README and `PLAN.md` name the folder |
| Offline | No network code in ours. `PLAN.md` had been corrected before. The README now says that WebView2 can contact Microsoft by itself, that we switch it off, and that an update can change that |
| Small | The window brings 123 crates with it. `PLAN.md` says so now. The program that runs as admin uses two, for calling Windows |
| Little code with admin rights | Still true. The helper is built from the main workspace alone. Started by hand, it only named `whatfilled.exe`. Now it names the window too |
| No accounts, no telemetry | Still true |

**4. The documents:**
- **`README.md`:** the window first, with a picture of the made-up disk for light and dark mode, the link to the demo, the download steps, and then the command. It uses the safe claim, and never "first" or "only" about other tools. The pictures were made again, because the hint below the map changed in Stage 6.
- **`LIMITS.md`:** new are periods in the past, and files with a date in the future.
- The README already links to the demo and names v0.2.0. Until both are published, that link and the name in the command for the attestation lead nowhere. So merging and publishing belong close together.

**5. `NOW.md`:** the window and the demo are in the working list, with the open problems and the steps that are left. It says that v1 is complete, and that v0.2.0 is not published.

**Skipped, from "Verify":** the published zip can't be checked, because there is none. The private trial release passed its checksum and `gh attestation verify` in Stage 7. The published demo can't be tried either. Built from the fresh clone it works, and it links to the releases page.

**The CI result of Stage 7** (`0b19517`): CI and fuzzing are green.

---

# After These Stages
- **v1 is complete:** anyone with an NTFS drive can open a window, drag a slider, and see what arrived and when, on the first run. Anyone without one can try it in the browser.
- The portfolio has a live demo that runs the real parser and not a mock-up.
- Still deferred on purpose (see `PLAN.md`): saved scans, the USN journal, the backup checker, and any feature that changes files.
- **Next:** no new features until people have used it. Apply to SignPath Foundation for free signing, which asks for an existing release and some reputation, and fix what the first users report.

**Afterwards, on Charlie's word (item 6):** merged as `2fa2598`. The demo is online at https://charlieramus.github.io/whatfilled/. Tried there in Edge, also at 360 pixels and in a frame with `sandbox`: no errors, and it asks no other site for anything. v0.2.0 is published. Its public zip is the same as the checked draft, passes its checksum and `gh attestation verify` for the tag, and Defender finds nothing. CI on the Stage 8 commit (`56c1199`) and on the merge is green. Still open: item 2, the second person, and item 7, winget.
