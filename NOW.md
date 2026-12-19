# NOW

Where WhatFilled stands. Read this first, then `PLAN.md`.

**Last updated:** 2026-12-19

## Build state
| Log | What | State |
|---|---|---|
| `UPDATELOGV1.md` | v1 1/3: the NTFS parser | Done, all 7 stages |
| `UPDATELOGV2.md` | v1 2/3: command line, admin helper, "arrived" and "may have grown", first release | **Next**: written, not started |
| V3 (not written) | v1 3/3: window, live demo, launch | Planned |

## Working
The parser lists every file in an NTFS image, and matches Windows exactly on the test volume. Damaged and malicious images end in an error or a partial list, with limits on time and memory, and CI fuzzes the parser on every push. It has not been tried on a real drive.

## Direction (settled, don't reopen)
- Read-only. It never deletes, moves or uploads anything.
- Claude writes the parser as well as its tests. Charlie changed this on 2026-12-18; the first plan was for Charlie to write it by hand.
- "Arrived" and "may have grown" are separate answers and are never merged into one number.
- The USN journal is out of v1.
- Staying small is the point. New features go on the "Won't do" list unless they help answer "what filled this drive, and when?"

## Open
For V2 to deal with:
- **Reading a live drive.** The code that does this must report a read past the end as `UnexpectedEof`, or the check on the size of the MFT does not work. Windows also only reads whole sectors from a raw drive, and the parser does not ask for that.
- **Memory.** On hand-built volumes the list takes about 770 bytes per file at its peak, and 330 afterwards. A drive with a million files would need roughly 750 MB, if that holds. Measure it on a real drive before making it smaller.

Not proven yet:
- Only one volume made by Windows has been tested, with 52 files and folders. An MFT in several pieces is only tested with hand-built bytes, and disks with 4096-byte sectors are not tested at all.
- The WebAssembly build compiles in CI, but nothing has run it.
