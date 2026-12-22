# LEDGER — every build log, one line each

**Read this, not the logs.** A log is a set of instructions written for an agent to
execute; once executed it is a historical artifact and usually misleading. This table is
the history. The logs are beside it, as `UPDATELOGV<N>.md`.

Statuses: `planned` · `in progress` · `done` · `abandoned`

| # | Title | Status | Date | What it actually changed |
|---|---|---|---|---|
| 1 | v1 1/3: the NTFS parser | done | 2026-12-18 | Our own MFT parser, matched to Windows on the test volume, fuzzed in CI |
| 2 | v1 2/3: command line, admin helper, first release | done | 2026-12-19 | `whatfilled C: --since 7d`, the admin helper and its pipe, "arrived" and "may have grown", v0.1.0 |
| 3 | v1 3/3: window, live demo, launch | done | 2026-12-19 | The Tauri window, the WebAssembly demo on GitHub Pages, v0.2.0, repo public |
| 4 | v0.3.0 1/3: say what things are | done | 2026-12-20 | Labels for 29 well-known places (`crates/arrivals/src/labels.rs`) |
| 5 | v0.3.0 2/3: the biggest day | done | 2026-12-20 | The day of the period on which the most arrived, in the window and the demo |
| 6 | v0.3.0 3/3: copy as text, and the release | done | 2026-12-20 | "Copy as text", the same as the command's report; v0.3.0 |
| 7 | v0.4.0 1/3: from the answer to the file | done | 2026-12-20 | Rows lead to the map, with "Show in Explorer" |
| 8 | v0.4.0 2/3: what kind of files | done | 2026-12-20 | The biggest new files, and eight kinds by ending (`categories.rs`) |
| 9 | v0.4.0 3/3: how full the drive is, and the release | done | 2026-12-20 | Windows' free space on the first screen, the answer and the command; v0.4.0 |
| 10 | v0.5.0 1/2: read again and compare | done | 2026-12-20 | "Read again" and a comparison of two readings in memory, by record; not released |
| 11 | v0.5.0 2/2: the installer and the release | done | 2026-12-21 | An NSIS installer for all users in Program Files beside the zip (`ui/app/tauri.conf.json`, `installer.nsh`, `package.ps1`), installed, read with and uninstalled by CI (`try-installer.ps1`) and by Charlie on C: with nothing left; version 0.5.0; winget manifests for `nullsoft`/machine, with the checksum of the public setup; v0.5.0, published before the test with a second person, which still has not happened |
| 12 | v0.6.0 1/4: what is gone, by name | done | 2026-12-21 | The first reading keeps the names of files of 1 MB or more (`Names` in `crates/arrivals/src/compare.rs`; 39,281 files and 2.5 MB on C:), and "Gone" lists them with their old path above the folders, in the window and the demo; `README.md` and `LIMITS.md` say so; not released |
| 13 | v0.6.0 2/4: the map's borders, and pink for gone | done | 2026-12-21 | Edges and names shrink with depth (`Border` in `crates/view/src/layout.rs`; 71.4% → 76.7% of the demo's map for files, 30% → 50% in a path 12 deep), folders under 20 × 20 pixels stay closed so that the slider stays at 7 and 10 ms, chains of folders are one block ("Users › alex"), and a dashed pink edge marks folders that something is gone from (`gone_blocks` in `ui/bridge`), with rows under "Gone" that lead there; not released, not yet tried on C: |
| 14 | v0.6.0 3/4: map tabs and Age | done | 2026-12-21 | "Arrived", "Changes" and "Age" are real tabs above the large line, each one entry in `tabs` in `ui/page/page.js`, and a change of the tab keeps the folder, the mark and the scroll position; Age colours the map by how long nothing changed, from the later of arrival and last change (`crates/arrivals/src/age.rs`, the question `age` in `ui/bridge`, 57 ms for 2 million files), in five steps from green to dark red-brown and "unknown", with a key that lights one step; Charlie kept the colours; the made-up disk is 900 days old now; not released, not yet tried in the window or on C: |
| 15 | v0.6.0 4/4: Downloaded, and the release | done | 2026-12-21 | The tab "Downloaded" colours in teal the files that have the stream `Zone.Identifier` (`crates/arrivals/src/downloaded.rs`, the question `downloaded` in `ui/bridge`, 26 ms for 2 million files), never what is in it; version 0.6.0; tried on C: with two readings, where a deleted file was found by name and in pink, and 43.6 GB are marked; winget manifests with the checksum of the public setup; v0.6.0, published before the test with a second person, which still has not happened |
