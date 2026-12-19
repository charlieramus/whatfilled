# NOW

Where WhatFilled stands. Read this first, then `PLAN.md`.

**Last updated:** 2026-12-19

## Build state
| Log | What | State |
|---|---|---|
| `UPDATELOGV1.md` | v1 1/3: the NTFS parser | Done, all 7 stages |
| `UPDATELOGV2.md` | v1 2/3: command line, admin helper, "arrived" and "may have grown", first release | **In progress**: Stages 1 and 2 done, Stage 3 is next |
| V3 (not written) | v1 3/3: window, live demo, launch | Planned |

## Working
The parser lists every file in an NTFS image, and matches Windows exactly on the test volume. Damaged and malicious images end in an error or a partial list, with limits on time and memory, and CI fuzzes the parser on every push. On Charlie's C: drive (1.85 million files and folders) it reads every record in about 25 seconds, with at most 366 MB of memory, and the total is within 0.1% of WinDirStat's once hard links are counted the same way.

## Direction (settled, don't reopen)
- Read-only. It never deletes, moves or uploads anything.
- Claude writes the parser as well as its tests. Charlie changed this on 2026-12-18; the first plan was for Charlie to write it by hand.
- "Arrived" and "may have grown" are separate answers and are never merged into one number.
- The USN journal is out of v1.
- Staying small is the point. New features go on the "Won't do" list unless they help answer "what filled this drive, and when?"

## Open
For V2 to deal with:
- **Modified dates of open files can be late.** For 39 of 2 million names on C:, Windows had a newer modified date than the disk. 38 were open in a program, and Windows would not say for the other one. In the run that listed the fields, no created date differed. "May have grown" in Stage 4 has to allow for this.

Not proven yet:
- Only one real drive has been tried. Disks with 4096-byte sectors were tested on a virtual disk, not on real hardware.
- The WebAssembly build compiles in CI, but nothing has run it.
