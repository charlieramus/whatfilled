# NOW

Where WhatFilled stands. Read this first, then `PLAN.md`.

**Last updated:** 2026-12-19

## Build state
| Log | What | State |
|---|---|---|
| `UPDATELOGV1.md` | v1 1/3: the NTFS parser | Done, all 7 stages |
| `UPDATELOGV2.md` | v1 2/3: command line, admin helper, "arrived" and "may have grown", first release | Done, all 7 stages |
| V3 (not written) | v1 3/3: window, live demo, launch | **Next**: write the log |

## Working
**The command.** `whatfilled C: --since 7d` shows what arrived and what may have grown, on the first run. Charlie tried it on C: and found the answer useful. It takes about half a minute after the admin prompt, and up to about 785 MB of memory for both programs together.

| Part | What it is |
|---|---|
| `crates/cli` | `whatfilled.exe`: arguments and the report. Runs as a normal user |
| `crates/helper` | `whatfilled-helper.exe`, the only part that runs as admin, and the library that starts it and gets the list through a pipe. `read_drive` is what V3's window should call |
| `crates/arrivals` | The two answers, as pure logic. Builds for WebAssembly |
| `crates/ntfs` | The parser. Builds for WebAssembly |

**Releases.** A tag that starts with `v` makes a draft with a checksum and a build attestation (`.github/workflows/release.yml`). Only Charlie decides when to publish. [`v0.1.0`](https://github.com/charlieramus/whatfilled/releases/tag/v0.1.0) is out since 2026-12-19, and the public download passes its checksum and attestation. The repo is public since the same day.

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
- Only one real drive has been tried, on one computer. Disks with 4096-byte sectors were tested on a virtual disk, not on real hardware.
- Nobody but Charlie has used it.
- An admin prompt answered by another account was not tried. The pipe is made for it.
- The WebAssembly builds compile in CI, but nothing has run them.

Could be better:
- The helper and the command both hold the whole list for a moment. Sending it in pieces would nearly halve the memory.
- While the drive is read, nothing shows how far it is. V3's window will want that.
- Not signed, so Windows warns about it. Applying to SignPath Foundation is planned after the release.
