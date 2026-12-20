# NOW

Where WhatFilled stands. Read this first, then `PLAN.md`.

**Last updated:** 2026-12-19

## Build state
| Log | What | State |
|---|---|---|
| `UPDATELOGV1.md` | v1 1/3: the NTFS parser | Done, all 7 stages |
| `UPDATELOGV2.md` | v1 2/3: command line, admin helper, "arrived" and "may have grown", first release | Done, all 7 stages |
| `UPDATELOGV3.md` | v1 3/3: window, live demo, launch | Done, all 8 stages. **v1 is complete, but v0.2.0 is not published yet** (see Next) |

## Working
**The window.** `whatfilled-window.exe` reads a drive and shows a map and a timeline. Dragging over the timeline lights up what arrived, a click goes into a folder, and a file can be shown in Explorer. Charlie tried it on C: and it told them what filled the drive. It is usable after about half a second, and needs up to about 900 MB of memory while it reads, all parts together.

**The demo** is the same page and the same parser in the browser, on a made-up disk. It is ready, but not published yet. Its address will be https://charlieramus.github.io/whatfilled/. `docs/demo.md` says how to build it and how to put it into another page.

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
| `crates/arrivals` | The two answers, as pure logic. Builds for WebAssembly |
| `crates/ntfs` | The parser. Builds for WebAssembly |

**Releases.** A tag that starts with `v` makes a draft with a checksum and a build attestation (`.github/workflows/release.yml`). It starts the window on Windows with WebView2, where it reads a real C:, and without WebView2. Only Charlie decides when to publish. `v0.2.0` is not out yet. `v0.2.0-rc.1` is a private trial of it. [`v0.1.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.1.0) is out since 2026-12-19, and the public download passes its checksum and attestation. The repo is public since the same day.

**The parser.** It lists every file in an NTFS image, and matches Windows exactly on the test volume. Damaged and malicious images end in an error or a partial list, with limits on time and memory, and CI fuzzes the parser on every push. On Charlie's C: drive (1.85 million files and folders) it reads every record in about 25 seconds, with at most 366 MB of memory, and the total is within 0.1% of WinDirStat's once hard links are counted the same way.

## Direction (settled, don't reopen)
- Read-only. It never deletes, moves or uploads anything.
- Claude writes the parser as well as its tests. Charlie changed this on 2026-12-18; the first plan was for Charlie to write it by hand.
- "Arrived" and "may have grown" are separate answers and are never merged into one number.
- The USN journal is out of v1.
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
- The command shows a percentage while it reads, but nobody has watched it in a real terminal.
- WebView2's own connections are switched off, mostly with undocumented switches. An update can bring them back, so the window is never called "offline". Measure it again now and then.
- winget: the manifest works here, but Microsoft has not looked at it. Uninstalling leaves an entry on the PATH, which is a known bug of winget.

Could be better:
- The helper and the command both hold the whole list for a moment. Sending it in pieces would nearly halve the memory.
- Not signed, so Windows warns about it. Applying to SignPath Foundation is planned after the release.

## Next
1. The test with a second person, with the zip of `v0.2.0-rc.1`. Fix what stops them.
2. Each on Charlie's word: merge; publish the demo (Pages with "GitHub Actions" as source, the variable `PUBLISH_DEMO` set to `true`, and the address as the repo's homepage); tag `v0.2.0`, publish the draft and check the public zip. The README already links to the demo and names v0.2.0, so these belong close together.
3. Then the winget request, also on Charlie's word: put the checksum of the published zip into `scripts/winget`. Microsoft's contributor agreement can only be accepted by Charlie.

After that: no new features until people have used it. Apply to SignPath Foundation, and fix what the first users report. Saved scans, the USN journal and the backup checker stay deferred (see `PLAN.md`).
