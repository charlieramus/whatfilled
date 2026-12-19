# NOW

Where WhatFilled stands. Read this first, then `PLAN.md`.

**Last updated:** 2026-12-18

## Build state
| Log | What | State |
|---|---|---|
| `UPDATELOGV1.md` | v1 1/3: the NTFS parser | Stages 1 to 5 done. Next: Stage 6 (broken and hostile input), then Stage 7 |
| V2 (not written) | v1 2/3: command line, admin helper, first release | Planned |
| V3 (not written) | v1 3/3: window, live demo, launch | Planned |

## Working
The parser lists every file in an NTFS image, and matches Windows exactly on the test volume. It has not been tried on a real drive, and is not yet hardened against damaged or malicious images (Stage 6).

## Direction (settled, don't reopen)
- Read-only. It never deletes, moves or uploads anything.
- Claude writes the parser as well as its tests. Charlie changed this on 2026-12-18; the first plan was for Charlie to write it by hand.
- "Arrived" and "may have grown" are separate answers and are never merged into one number.
- The USN journal is out of v1.
- Staying small is the point. New features go on the "Won't do" list unless they help answer "what filled this drive, and when?"

## Open
- `total_sectors` is trusted, so a malicious image can claim a huge MFT and make the listing run almost for ever. Stage 6 has to limit this.
