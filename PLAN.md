# WhatFilled: plan

Your C: drive lost 40 GB and you don't know why. WhatFilled reads the drive's own file index and shows what arrived and when, on the first run, with no earlier scan.

## What the user does
1. Downloads one app from GitHub Releases.
2. Picks a drive and accepts the Windows admin prompt.
3. Sees a treemap with a time slider. Dragging it lights up what arrived in that period.
4. Clicks a block to see the folder, its size and its dates, and opens it in Explorer.

The command line comes first: `whatfilled C: --since 7d`.

## Two answers, kept apart
| Answer | Meaning | Source |
|---|---|---|
| **Arrived** | This file appeared on the drive in this period | The creation dates NTFS stores |
| **May have grown** | Large, created earlier, changed in this period. It could be the cause, but the growth can't be measured from one scan | Creation and modified dates, plus size |

"Arrived" is **not** "the drive grew by this much". If an app update replaces 5 GB with 5 GB, 5 GB arrived and the drive did not grow. The screen has to say this.

## Where the answer can be wrong
- Deleted files are not shown, so past usage can't be fully rebuilt.
- Some unzip tools and installers rewrite a file's creation date. NTFS keeps a second set of dates that often shows the real one, but a later rename or move can overwrite that too.
- A file that grew, such as a virtual disk or a database, shows only as "may have grown".
- NTFS drives only.

## Similar tools (checked 2026-12-18 by reading their source, not by running them)
| Tool | What it already does | What's left |
|---|---|---|
| [TreeMap-Disk-Visualizer](https://github.com/Prithvi-Web/TreeMap-Disk-Visualizer) | A calendar of bytes per day. Dragging across days filters the treemap. Works on the first scan | Its creation-date mode reads at most 20,000 files. Its USN journal idea was not built |
| [DiskRoot](https://github.com/JayD108/DiskRoot) | Fast MFT scan that reads creation dates. Compares scans | Creation dates were only found feeding its compression suggestions. Its age colours use the modified date |
| [DiskStrata](https://github.com/0xE2E/diskstrata) | Read-only report that explains folders | Growth needs a second scan |
| WinDirStat, WizTree, TreeSize | Treemaps and size lists | No first-run arrival view found |

**Safe claim:** "shows when every file on the drive arrived, on the first run". Never claim "first" or "only".

## Decisions
| Question | Decision | Why |
|---|---|---|
| Engine | Rust, with our own MFT parser | It is the hard part, and the part worth showing |
| Parser | A pure library with no dependencies | Testable without admin, and reusable in the browser demo |
| Window | Tauri, added last | The same interface can run as the demo |
| Admin | The app runs as a normal user. A small helper asks for admin, reads, and exits | Less code with admin rights |
| Demo | The real parser compiled to WebAssembly, reading a made-up disk | It is the product, not a mock-up |
| Licence | MIT | Simple, and works with free signing for open source |
| Signing | v1 ships unsigned, with checksums and build attestations. Apply to SignPath Foundation afterwards | It asks for an existing release and some reputation |

## Promises, and how they are checked
| Promise | Check |
|---|---|
| Read-only | The helper opens the drive for reading only, and is short enough to read in one sitting. WebView2 needs a temporary folder, which the window removes when it closes |
| Keeps nothing | No scan and no history is written. The temporary folder of the window was searched for names from a real drive, also after it was ended by force, and had none. The exceptions are in `LIMITS.md`: a crash of WebView2, and Windows' own clipboard history |
| Offline | No network code of ours. Tauri's WebView2 makes its own connections to Microsoft. The window switches them off, but mostly with undocumented switches, so it is never called "offline" |
| Small | Every dependency that we chose has a written reason. The parser has none. The window brings 123 crates with it. The program that runs as admin uses only two, for calling Windows |
| Correct | Graded against answers from Windows, and repeatable with one command |
| Honest | `LIMITS.md` lists what it gets wrong |

## Won't do
Deleting or moving files, cleanup suggestions, syncing or copying, duplicate finding, accounts, telemetry, AI features, background services.

Saved scans: they would show exactly how much a file grew, but they mean keeping a list of everybody's file names on the disk. WhatFilled is temporary: it reads, answers and keeps nothing (decided by Charlie on 2026-12-19). Comparing two readings while the window is open is something else: both are only in memory, and gone when it closes (decided on 2026-12-20, for v0.5.0).

## Later, maybe
- USN journal, for deletes and renames. It has no sizes and its history may be short.
- "Is my backup complete?": a read-only comparison of a drive and its backup.

## Build order
1. **V1:** parser.
2. **V2:** command line on a real drive, then the first public release. Check: total within 1% of WinDirStat, with larger differences explained.
3. **V3:** window, demo, winget. Check: one person who isn't Charlie finds what filled their drive without help.
4. **v0.3.0 (V4 to V6):** labels, the biggest day, copy as text.
5. **v0.4.0 (V7 to V9):** rows that lead to the file, the biggest new files, kinds of files, how full the drive is.
6. **v0.5.0 (V10 and V11):** read again and compare, an installer, and then winget.
7. **v0.6.0 (V12 to V15):** what is gone, by name, a map with more room for files, and tabs that colour it by age and by what was downloaded.

**Target: v1 in 4 weeks or less.** If it slips, cut winget first, then the window. The command line and the demo can stand on their own.
