# NOW

Where WhatFilled stands. Read this first, then `PLAN.md`.

**Last updated:** 2026-12-20

## Build state
| Log | What | State |
|---|---|---|
| `UPDATELOGV1.md` | v1 1/3: the NTFS parser | Done, all 7 stages |
| `UPDATELOGV2.md` | v1 2/3: command line, admin helper, "arrived" and "may have grown", first release | Done, all 7 stages |
| `UPDATELOGV3.md` | v1 3/3: window, live demo, launch | Done, all 8 stages. **v1 is complete and published** |
| `UPDATELOGV4.md` | v0.3.0 1/3: say what things are | Done, all 3 stages |
| `UPDATELOGV5.md` | v0.3.0 2/3: the biggest day | Done, both stages |
| `UPDATELOGV6.md` | v0.3.0 3/3: copy the answer as text, and the release | Done, all 4 stages. **v0.3.0 is published** |
| `UPDATELOGV7.md` | v0.4.0 1/3: from the answer to the file | Done, all 3 stages |
| `UPDATELOGV8.md` | v0.4.0 2/3: what kind of files | Done, all 4 stages |
| `UPDATELOGV9.md` | v0.4.0 3/3: how full the drive is, and the release | Done, all 4 stages. **v0.4.0 is published** |

## Working
**The window.** `whatfilled-window.exe` reads a drive and shows a map and a timeline. Dragging over the timeline lights up what arrived, a click goes into a folder, and a file can be shown in Explorer. Charlie tried it on C: and it told them what filled the drive. It is usable after about half a second, and needs up to about 950 MB of memory while it reads, all parts together. From the click to the answer, C: took between 23 and 40 s, and 29 s the last time.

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

**It keeps nothing.** The window's temporary folder was searched for names from C:, while it was open and after it was ended by force, and had none. The exception is a crash of WebView2 itself: it saves a piece of its memory, which Windows can send to Microsoft if its settings allow that. Tauri has no way to switch this off. `LIMITS.md` and `README.md` say so.

**The command.** `whatfilled C: --since 7d` shows what arrived and what may have grown, on the first run. Charlie tried it on C: and found the answer useful. It takes about half a minute after the admin prompt, and up to about 785 MB of memory for both programs together.

| Part | What it is |
|---|---|
| `ui/app` | `whatfilled-window.exe` (Tauri). Runs as a normal user, in a workspace of its own |
| `ui/page` | The page that the window and the demo share, without a framework |
| `ui/bridge` | Questions and answers between the page and the Rust code, the same for both |
| `ui/demo` | The demo: the page, with the parser as WebAssembly |
| `crates/view` | The map and the timeline, as pure logic |
| `crates/made-up` | Builds made-up NTFS disks, for the demo and the tests |
| `crates/cli` | `whatfilled.exe`: arguments and the report. Runs as a normal user |
| `crates/helper` | `whatfilled-helper.exe`, the only part that runs as admin, and the library that starts it and gets the list through a pipe. The window and the command both use it |
| `crates/arrivals` | The two answers, the labels and the kinds, as pure logic. Builds for WebAssembly |
| `crates/ntfs` | The parser. Builds for WebAssembly |

**Releases.** A tag that starts with `v` makes a draft with a checksum and a build attestation (`.github/workflows/release.yml`). It starts the window on Windows with WebView2, where it reads a real C:, and without WebView2. Only Charlie decides when to publish. [`v0.4.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.4.0) is out since 2026-12-20, and its public download passes its checksum and attestation. [`v0.3.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.3.0) is out since 2026-12-20, and its public download passes its checksum and attestation. [`v0.2.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.2.0), the first one with the window, is out since 2026-12-19, and its public download passes its checksum and attestation. [`v0.1.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.1.0) is out since 2026-12-19, and the public download passes its checksum and attestation. The repo is public since the same day.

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
- Only one real drive of a person has been tried, on one computer. Besides that, the window and the command read the C: of GitHub's Windows machines. Disks with 4096-byte sectors were tested on a virtual disk, not on real hardware.
- **Nobody but Charlie has used it.** The test of V3's Stage 8, where a second person finds out what filled their own drive without help, was put off.
- An admin prompt answered by another account was not tried. The pipe is made for it.
- A real screen reader, a real phone and Safari were not tried.
- From the top of the page, nothing says that the lists below can be clicked, or that there is a view of files. With the keyboard, they are 11 and 12 Tabs away. Watch the second person for this before changing it.
- After a click on a kind, it was somewhat unclear to Charlie that the whole map changes. The note above the map now looks like the pressed button. Charlie has not seen that yet, nor the new place of the free space. Watch the second person for this too.
- A card reader without a card, a locked BitLocker drive and a network drive were not tried on the first screen, because the PC here has only C:.
- The demo in a frame that is higher than the screen: after a click on a row, the top of the map can be out of sight, because the frame doesn't move the page around it.
- The command shows a percentage while it reads, but nobody has watched it in a real terminal.
- WebView2's own connections are switched off, mostly with undocumented switches. An update can bring them back, so the window is never called "offline". Measure it again now and then.
- winget: the manifest worked here with v0.2.0. With v0.3.0 only `winget validate` was run, and Microsoft has not looked at it. Uninstalling leaves an entry on the PATH, which is a known bug of winget.

Could be better:
- The helper and the command both hold the whole list for a moment. Sending it in pieces would nearly halve the memory.
- Not signed, so Windows warns about it. Applying to SignPath Foundation is planned after the release.

## Next
1. The test with a second person, with `v0.4.0`. It can be over a call with a shared screen. What stops them is fixed before `v0.5.0` starts.
2. `v0.5.0`, not written yet: read again and compare (in memory only), then an installer with an entry in the Start menu.
3. The winget request, with the installer of `v0.5.0` and on Charlie's word. Only Charlie can accept Microsoft's contributor agreement. The manifest of `v0.3.0` in `scripts/winget` is not sent: it is for a zip, and changing the kind of installer later can stop updates.

After that, once some people use it: apply to SignPath Foundation, after asking them about Microsoft's `WebView2LoaderStatic.lib` in the window, and fix what the first users report. The USN journal and the backup checker stay deferred (see `PLAN.md`).
