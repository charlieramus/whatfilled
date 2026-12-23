# NOW

Where WhatFilled stands. Read this first, then `PLAN.md`.

**Last updated:** 2026-12-22

## Build state
| Log | What | State |
|---|---|---|
| `updatelogs/UPDATELOGV1.md` | v1 1/3: the NTFS parser | Done, all 7 stages |
| `updatelogs/UPDATELOGV2.md` | v1 2/3: command line, admin helper, "arrived" and "may have grown", first release | Done, all 7 stages |
| `updatelogs/UPDATELOGV3.md` | v1 3/3: window, live demo, launch | Done, all 8 stages. **v1 is complete and published** |
| `updatelogs/UPDATELOGV4.md` | v0.3.0 1/3: say what things are | Done, all 3 stages |
| `updatelogs/UPDATELOGV5.md` | v0.3.0 2/3: the biggest day | Done, both stages |
| `updatelogs/UPDATELOGV6.md` | v0.3.0 3/3: copy the answer as text, and the release | Done, all 4 stages. **v0.3.0 is published** |
| `updatelogs/UPDATELOGV7.md` | v0.4.0 1/3: from the answer to the file | Done, all 3 stages |
| `updatelogs/UPDATELOGV8.md` | v0.4.0 2/3: what kind of files | Done, all 4 stages |
| `updatelogs/UPDATELOGV9.md` | v0.4.0 3/3: how full the drive is, and the release | Done, all 4 stages. **v0.4.0 is published** |
| `updatelogs/UPDATELOGV10.md` | v0.5.0 1/2: read again and compare | Done, all 6 stages. Stage 1 changed nothing, because the test with a second person has not happened yet |
| `updatelogs/archive/UPDATELOGV11.md` | v0.5.0 2/2: the installer and the release | Done, all 4 stages. Stage 1 changed nothing, for the same reason. **v0.5.0 is published** |
| `updatelogs/archive/UPDATELOGV12.md` | v0.6.0 1/4: what is gone, by name | Done, all 3 stages |
| `updatelogs/archive/UPDATELOGV13.md` | v0.6.0 2/4: the map's borders, and pink for gone | Done, all 4 stages |
| `updatelogs/archive/UPDATELOGV14.md` | v0.6.0 3/4: map tabs and Age | Done, all 4 stages. Not released |
| `updatelogs/archive/UPDATELOGV15.md` | v0.6.0 4/4: downloaded, and the release | Done, all 4 stages. **v0.6.0 is published** |

## Working
**The window.** `whatfilled-window.exe` reads a drive and shows a map and a timeline. Dragging over the timeline lights up what arrived, a click goes into a folder, and a file can be shown in Explorer. Charlie tried it on C: and it told them what filled the drive. It is usable after about half a second, and needs up to about 950 MB of memory while it reads, all parts together, and about 1 GB when it reads again to compare. From the click to the answer, C: took between 23 and 40 s, and 29 s the last time.

**The demo** is the same page and the same parser in the browser, on a made-up disk. It is online at https://charlieramus.github.io/whatfilled/ since 2026-12-19, and every push to `main` that passes CI updates it. `docs/demo.md` says how to build it and how to put it into another page.

**New in v0.3.0.** Charlie tried all three on C: on 2026-12-20, and they do what they should.
- **Labels.** The command, the lists and the details say what a well-known place is, such as "Windows hibernation file", beside its path. The list is `crates/arrivals/src/labels.rs`: 29 places, each with a page by its maker as the source. It goes by the place only, and never gives advice. On C:, 3 of the first 5 large files have one, but hardly any of the places where something arrived.
- **The biggest day.** Under the large answer, the window and the demo say on which day of the chosen period the most arrived. A click chooses that day, and the same line leads back. It is about what arrived only, and the command doesn't have it.
- **Copy as text.** A box shows the answer as the command writes it. It can be changed there and then copied. `crates/cli/tests/report.txt` keeps both the same.

**New in v0.4.0,** published on 2026-12-20. Charlie tried all of it on C: on 2026-12-20: it works, and feels pretty good. It is not bare any more, and almost too crowded with text, but fine for the people that it is made for.
- **Rows lead to the map.** A click on a row of either list shows that folder or file on the map, with its details and "Show in Explorer", and "Back to the list" returns to the row. It works for files that are too small for a block too.
- **The biggest new files.** "Files" above the arrived list shows the 100 largest files that arrived, as another view of the same total. "Folders" comes first. On C:, 7 of the first 8 files are in one of the first 8 folders, but Charlie finds that the list shows something different.
- **What kind of files.** "Arrived" says how much of it is videos, programs and games, and so on, in eight kinds by the ending of the name. A click lights only that kind on the map, and nothing else changes. The list of endings is `crates/arrivals/src/categories.rs`. On C:, "Other" is 22.4% of what arrived in 7 days, 25.9% in 30 and 26.5% in 90.
- **How full the drive is,** as Windows says it: beside each drive on the first screen, in the line under the answer, and as the second line of the command and of the copied text. It is left out if Windows doesn't know it.

**New in v0.5.0,** published on 2026-12-21. Charlie downloaded the installer on 2026-12-21, installed it with the default choices, and tried all functions: it worked well. Windows showed "Windows protected your PC" first and then the admin prompt, as `README.md` says.
- **Read again.** After a reading, "Read again" reads the same drive once more, while the window is open. The page then shows what changed since the first reading, as its own view beside "What arrived, by date": new, grew, shrank and gone, to the byte, and gone by folder. Rows lead to the map, which lights what is new or grew. "Copy as text" has one line for it. In the demo, it reads the same made-up disk with some changes.
- **Only in memory.** The first reading is kept small, 24 bytes for each file and without names, until the second one is done. Both are gone when the window closes, another drive is read, or a second reading fails. Files are matched by their record, so a rename or a move is no change. Only the same drive, by Windows' serial number, is compared.
- **On C:** (V10 Stage 5), a new file of 2 GB, one that grew by 500 MB and a deleted one of 300 MB were found to the byte, and a file that was renamed and moved was no change. The files and Windows' free space agreed within about 1 MB. A second reading needed about 70 MB more memory than a first one, and was not slower. Charlie said that it would have told them what filled the drive, if they had read it before the 40 GB went missing.
- **The installer.** `whatfilled-<tag>-windows-x64-setup.exe` beside the zip, made by Tauri's bundler with NSIS. It asks for admin once, installs for all users in `C:\Program Files\WhatFilled`, so that no program of the user can swap the helper, and adds "WhatFilled" to the Start menu, with nothing on the desktop or the PATH. Uninstalling from Windows' settings removes all of it. A release attests it, and CI installs it on GitHub's Windows, reads C: with it and uninstalls it (`scripts/try-installer.ps1`). Charlie installed it here on 2026-12-20 (one prompt, "Unknown publisher", about 4 s), read C: and read again with it ("looked good", 45 MB had arrived), and uninstalled it: nothing was left, and no names from C: were found that it wrote. The zip stays, for those who don't want to install anything.

**New in v0.6.0,** published on 2026-12-21.
- **What is gone, by name** (V12). After "Read again", files that are gone and took 1 MB or more are listed with their old path, largest first, also if their folder is gone too. Below that, all gone files by folder, as before. Both are the same total, and the page says so.
- **For that, the first reading keeps those names,** and once each those of the folders above them. On C:, that is 39,281 files with 93.5% of all bytes, and 2.5 MB of memory. They are only in memory, and stay there as long as the comparison is shown.

- **Borders that shrink** (V13). On the map, edges and names get smaller with each level, counted from the folder that fills it, so what is deep inside many folders has room. On the demo's disk, 76.7% of the map is for files now, and 71.4% before. In a path of 12 folders with a file beside each, 50% and not 30%. Folders with less than 20 by 20 pixels inside stay closed.
- **Chains are one block** (V13): folders with nothing else in them than the next one, such as "Users › alex". A click goes to the last one, and Escape goes past all of them.
- **Pink for gone** (V13), only in the comparison: a dashed edge around the folder that something is gone from, with "1.2 GB gone" beside its name. The rows under "Gone" lead to that folder now, or to the nearest one that is still there.
- **The slider is as quick as before:** about 7 ms from a step to the picture on the demo's disk, and 10 ms on a made-up one with 2 million files (V13).
- **Tabs above the answer** (V14): "Arrived", "Changes" after "Read again", and "Age". They colour the same map in another way, and keep the folder, the mark and the place on the page. In `ui/page/page.js`, a tab is one entry.
- **Age** (V14): for how long a file has not changed, from the later of when it arrived and when it last changed, in five steps from green to dark red-brown, and "unknown" for dates that can't be right. The key has the total of each step, and a click lights only that one. The page never says "unused" and gives no advice. The answer takes 57 ms on a made-up drive with 2 million files. Charlie saw pictures of the demo on 2026-12-21, and kept the colours and the place of the tabs.
- **Downloaded** (V15): which files have the mark that Windows and browsers put on files from the internet, in teal, with the largest ones as a list. Only whether the mark is there, and never what is in it, because that can be the address of the download. The page says "at least" and "marked as downloaded", because many programs set no mark. The answer takes 26 ms on a made-up drive with 2 million files.
- **On C:** (V15 Stage 3, 930.5 GB): a new file, one that grew and a deleted one were found to the byte, the deleted one by its name and in pink. A reading took 19 s with the prompt, and 876 MB of memory, and 946 MB the second time. By age: 219 GB up to 30 days, 338 GB up to 6 months, 157 GB up to 1 year, 186 GB up to 2 years, 351 MB older, nothing unknown. 43.6 GB are marked as downloaded. Charlie went through all tabs by hand: "all good", and the marked amount makes sense.
- **What grew stays orange** in the comparison, together with what is new (Charlie, 2026-12-21).

**It keeps nothing.** The window's temporary folder was searched for names from C:, while it was open and after it was ended by force, and had none. The exception is a crash of WebView2 itself: it saves a piece of its memory, which Windows can send to Microsoft if its settings allow that. Tauri has no way to switch this off. `LIMITS.md` and `README.md` say so.

**The command.** `whatfilled C: --since 7d` shows what arrived and what may have grown, on the first run. Charlie tried it on C: and found the answer useful. It takes about half a minute after the admin prompt, and up to about 785 MB of memory for both programs together.

| Part | What it is |
|---|---|
| `ui/app` | `whatfilled-window.exe` (Tauri). Runs as a normal user, in a workspace of its own |
| `ui/page` | The page that the window and the demo share, without a framework |
| `ui/bridge` | Questions and answers between the page and the Rust code, the same for both |
| `ui/demo` | The demo: the page, with the parser as WebAssembly |
| `crates/view` | The map and the timeline, as pure logic |
| `crates/made-up` | Builds made-up NTFS disks, for the demo and the tests, and the demo's disk a little later |
| `crates/cli` | `whatfilled.exe`: arguments and the report. Runs as a normal user |
| `crates/helper` | `whatfilled-helper.exe`, the only part that runs as admin, and the library that starts it and gets the list through a pipe. The window and the command both use it |
| `crates/arrivals` | The two answers, the comparison of two readings, the labels and the kinds, as pure logic. Builds for WebAssembly |
| `crates/ntfs` | The parser. Builds for WebAssembly |

**Releases.** A tag that starts with `v` makes a draft with a checksum and a build attestation (`.github/workflows/release.yml`). It starts the window on Windows with WebView2, where it reads a real C:, and without WebView2. Only Charlie decides when to publish. [`v0.6.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.6.0) is out since 2026-12-21, and its public downloads, the installer and the zip, pass their checksums and attestations. [`v0.5.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.5.0) is out since 2026-12-21, and its public downloads, the installer and the zip, pass their checksums and attestations. [`v0.4.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.4.0) is out since 2026-12-20, and its public download passes its checksum and attestation. [`v0.3.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.3.0) is out since 2026-12-20, and its public download passes its checksum and attestation. [`v0.2.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.2.0), the first one with the window, is out since 2026-12-19, and its public download passes its checksum and attestation. [`v0.1.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.1.0) is out since 2026-12-19, and the public download passes its checksum and attestation. The repo is public since the same day.

**The parser.** It lists every file in an NTFS image, and matches Windows exactly on the test volume. Damaged and malicious images end in an error or a partial list, with limits on time and memory, and CI fuzzes the parser on every push. On Charlie's C: drive (1.85 million files and folders) it reads every record in about 25 seconds, with at most 366 MB of memory, and the total is within 0.1% of WinDirStat's once hard links are counted the same way.

## Direction (settled, don't reopen)
- Read-only. It never deletes, moves or uploads anything.
- Claude writes the parser as well as its tests. Charlie changed this on 2026-12-18; the first plan was for Charlie to write it by hand.
- "Arrived" and "may have grown" are separate answers and are never merged into one number.
- The USN journal is out of v1.
- It stays temporary: no saved scans and no history (2026-12-19). Two readings in memory, to compare them while the window is open, are fine (2026-12-20).
- First more to use, then winget, then SignPath (2026-12-20). This replaces "no new features until people have used it".
- Staying small is the point. New features go on the "Won't do" list unless they help answer "what filled this drive, and when?"

## Open
Known, and in `LIMITS.md`:
- A file whose created date was set back, and that was then renamed or moved, is missing from what arrived. One scan can't find these.
- Modified dates of open files can be late on the disk, so "may have grown" can miss the latest change. For 39 of 2 million names on C:, Windows had a newer date.

Not proven yet:
- Only the C: of one person has been tried, on one computer. Besides that, the window and the command read the C: of GitHub's Windows machines. Disks with 4096-byte sectors were tested on a virtual disk, not on real hardware.
- **Nobody but Charlie has used it.** The test of V3's Stage 8, where a second person finds out what filled their own drive without help, was put off. V10's and V11's Stage 1 were for what it finds, and changed nothing, because it has not happened yet. On 2026-12-21, Charlie decided to publish `v0.5.0` without it, and to do it after the changes for v0.6.0. Later that day, `v0.6.0` was published without it too, because Charlie can't do the test for the next few days.
- After three readings, closing the window with `taskkill` and then `CloseMainWindow` left the program running, idle and without a window, until it was ended. Its X after reading again closes it properly, as does `taskkill` on a new window. Not looked into.
- An admin prompt answered by another account was not tried. The pipe is made for it.
- A real screen reader, a real phone and Safari were not tried.
- From the top of the page, nothing says that the lists below can be clicked, or that there is a view of files. With the keyboard, they are 11 and 12 Tabs away. Watch the second person for this before changing it.
- After a click on a kind, it was somewhat unclear to Charlie that the whole map changes. The note above the map now looks like the pressed button. Charlie has not seen that yet, nor the new place of the free space. Watch the second person for this too.
- A locked BitLocker drive and a network drive were not tried on the first screen. A drive that is not ready and one without NTFS were seen there in V15, each with its reason.
- The demo in a frame that is higher than the screen: after a click on a row, the top of the map can be out of sight, because the frame doesn't move the page around it.
- The command shows a percentage while it reads, but nobody has watched it in a real terminal.
- WebView2's own connections are switched off, mostly with undocumented switches. An update can bring them back, so the window is never called "offline". Measure it again now and then.
- winget: the manifest in `scripts/winget` is for the installer of v0.6.0 now (`nullsoft`, for the machine), and passes `winget validate`. It has the checksum of the public setup since 2026-12-21. On 2026-12-22, winget upgraded v0.5.0 to v0.6.0 with it on Charlie's PC, from an elevated shell. A first install with winget was not tried here. winget did not recognise the WebView2 that was already there, and ran Microsoft's installer for it too. The request is [microsoft/winget-pkgs#514729](https://github.com/microsoft/winget-pkgs/pull/514729): Charlie accepted the contributor agreement, and all of Microsoft's automatic checks passed. It waits for a moderator. On 2026-12-22, about 6,500 new packages waited with it, and most of those merged that day were 7 weeks old, so expect mid-February 2027.
- The uninstaller offers "Delete the application data", which changes nothing for WhatFilled. Charlie found nothing strange about it.

Could be better:
- "Copy as text" for a period with an end, with a comparison, has 32 lines, 2 more than the limit of 30. The command has no such periods.
- The helper and the command both hold the whole list for a moment. Sending it in pieces would nearly halve the memory.
- Not signed, so Windows warns about it. Applying to SignPath Foundation is planned after the release.

**The GitHub page** was redone on 2026-12-22: a shorter `README.md` with two loops from `docs/media`, `CONTRIBUTING.md`, `SECURITY.md` with private reports, forms for issues, and topics. The loops have to be made again if the look changes. `scenes/`, which makes them, is 750 MB, on Charlie's PC only and ignored by git. `docs/media/social.png` is the picture for links, and only Charlie can set it, in the repo's settings on GitHub.

## Next
1. The test with a second person. **Charlie can't do it for the next few days** (said on 2026-12-21), so don't ask for it before then, and don't hold other work back for it. It can be over a call with a shared screen. Watch whether they see the tabs, click the rows, and understand pink and the colours of Age.
2. The winget request is sent ([#514729](https://github.com/microsoft/winget-pkgs/pull/514729)) and waits for a moderator, who is a volunteer. Answer what they ask. Once it is merged and `winget install CharlieRamus.WhatFilled` works, add that to `README.md`. Keep the fork `charlieramus/winget-pkgs` until then.

After that, once some people use it: apply to SignPath Foundation, after asking them about Microsoft's `WebView2LoaderStatic.lib` in the window, and fix what the first users report. The USN journal and the backup checker stay deferred (see `PLAN.md`).
