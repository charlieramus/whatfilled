charlie

# WhatFilled — v0.5.0 2/2: The Installer and the Release
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` first ("Next" and "Open"), then `PLAN.md`. V10 is merged: read again and compare is on `main`, not released. A release is still a zip with three programs (`scripts/package.ps1`, `.github/workflows/release.yml`), and `ui/app/tauri.conf.json` has `"bundle": { "active": false }`. This is log 2 of the v0.5.0 set (V10 read again and compare → V11 the installer, the release and winget).

**The installer = one `.exe` that puts the three programs in one folder, adds WhatFilled to the Start menu, and removes all of it again on uninstall.**

This log builds only that, and releases `v0.5.0`. It does **not** add new features, an updater, a PATH entry, signing (SignPath comes later, see `NOW.md`), or send anything to winget without Charlie's word.

## Decisions
Proposed by Claude on 2026-12-20. Charlie has not reviewed them yet.

- **NSIS, made by Tauri's bundler,** not MSI. winget handles it (`nullsoft`), it needs no WiX, and Tauri writes its uninstaller.
- **For all users, in Program Files.** `whatfilled-helper.exe` runs as admin. In a folder the user can write to, any program of that user could swap it before the next admin prompt. So the install asks for admin once. **This is the decision to look at first.** The other choice is per user, without a prompt, which keeps that hole open.
- **The zip stays** beside the installer, for those who don't want to install anything. The installer's kind can't change later without breaking winget updates, so it is settled here, before the first one is published.
- **WebView2:** the installer does not bundle it and does not download it. Windows 11 has it, and the window already says what to do without it.
- **Keeps nothing, still.** The installer writes the programs, a shortcut and an uninstall entry, and nothing about a drive. After uninstalling, nothing of WhatFilled is left except what `LIMITS.md` already names.
- **What the second person finds comes first,** in Stage 1. If the test has not happened, Stage 1 changes nothing and Stage 4 only makes the draft. `v0.5.0` is not published before the test.
- Release log, four stages.

---

## Before Stage 1 (Charlie, once)
- **The test with a second person,** with `v0.4.0` or `main`. Write what stopped or confused them under "Open" in `NOW.md`. Watch the three points there: that rows can be clicked, that a kind changes the whole map, and read again by hand.
- Look at the decision about Program Files above.
- The branch is `updatelog/v11`, from `main`.

Stages 3 and 4 need Charlie at the PC, for admin prompts.

---

# Stage 1 — What the Second Person Found

```
1. Read what the test found under "Open" in NOW.md. If nothing was written because it has
   not happened, change nothing, say so in the report, and stop here.
2. Fix what stopped them, in the window and the demo together, following docs/design.md.
   Something that only confused them gets a fix only if it is small. Otherwise it stays
   under "Open", with what was seen.
3. Nothing new goes in that does not answer "what filled this drive, and when?".

Verify: cargo test --workspace; the demo build; node --test; the browser test in Chrome.
Report what each finding became: fixed (with the file), left open (why), or not a problem.
```

## Stage 1 Report

**Nothing changed: the test with a second person has still not happened.** `NOW.md` still says "Nobody but Charlie has used it", and "Open" has no list of what stopped anyone. As the stage says, nothing of the app, the demo or the documents changed, and the Context says what follows from that: Stage 4 stops at the draft, and `v0.5.0` is not published before the test.

- **No point to fix.** The three things to watch for stay open in `NOW.md` as they are: that the lists can be clicked (11 and 12 Tabs away), that a click on a kind changes the whole map, and read again by hand on a real drive.
- **The test is still owed,** and is still the first item of "Next" in `NOW.md`. Stage 4 puts it there again.
- **The commit carries the log's own setup,** which was not yet committed: the ten earlier logs moved into `updatelogs/`, `updatelogs/LEDGER.md`, this log, and the paths in `NOW.md` and `scripts/date-cases.ps1` that point at them.
- **This PC had no Rust.** There was no `cargo`, no rustup and no C++ build tools, so before the checks I installed rustup (which took 1.100.1 from `rust-toolchain.toml`), Visual Studio Build Tools 2022 with the C++ tools, `wasm-bindgen-cli` 0.2.130 and `cargo-deny`, and Google's chromedriver 159 for Chrome 159.0.8154.107. None of this is in the repo.

**Checks:** format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 215 tests with Rust (185 and 30), the demo build (605,608 bytes of WebAssembly, 153,426 as a download), 29 tests with `node --test`, and the browser test in Chrome (12 pass). All pass, the same numbers as at the end of V10. CI has not run yet.

---

# Stage 2 — The Installer

```
1. Turn on Tauri's bundler for NSIS only in ui/app/tauri.conf.json: for all users, a
   Start menu entry named WhatFilled, the existing icons, no WebView2 bootstrapper, and
   whatfilled-helper.exe and whatfilled.exe beside the window (the window finds the
   helper beside itself, as in the zip).
2. scripts/package.ps1 makes whatfilled-<tag>-windows-x64-setup.exe beside the zip, and
   both go into SHA256SUMS.txt. The licences in scripts/licences go into both.
3. release.yml attests the installer as well, and adds it to the draft.
4. Add a CI job on a plain Windows: install silently (/S), check that the three programs
   and the shortcut are there, start the window with scripts/try-window.ps1 on that
   folder, uninstall silently, and check that the folder, the shortcut and the uninstall
   entry are gone.

Verify: package.ps1 runs here and makes both files; a trial tag (v0.5.0-rc.1) makes a
draft with both, its checksums and attestations, and the new job passes. Delete the draft.
```

## Stage 2 Report

**A release now makes an installer beside the zip, and CI installs it, reads C: with it and uninstalls it on a plain Windows.** Three `stage2v11-red` commits came before this one, while the trial ran in CI.

- **The bundler,** `ui/app/tauri.conf.json`: NSIS only, `perMachine` (Program Files, for all users, one admin prompt), WebView2 `skip`, the existing `icons/icon.ico`, `mainBinaryName` `whatfilled-window` so that the program has the same name as in the zip, and `publisher` "Charlie Ramus". Without that, Tauri takes "github" from the identifier, for the list of programs and the registry.
- **`ui/app/installer.nsh`,** three hooks into Tauri's template. Tauri puts a shortcut on the desktop when installing silently, and offers one on its last page. The hooks remove both, so the only entry is "WhatFilled" in the Start menu. Tauri also keeps `HKLM\Software\Charlie Ramus\WhatFilled`, the install folder, unless "Delete the application data" is ticked. WhatFilled has no such data, so the hooks always delete that key, except for an update.
- **`scripts/package.ps1`** builds the window once, with `cargo tauri build` (tauri-cli 2.13.1, checked), and the zip and the installer get the same `whatfilled-window.exe`. `whatfilled.exe` and `whatfilled-helper.exe` go in as Tauri's "externalBin", beside the window, and `LICENSE.txt`, `LIMITS.md` and `licences\` as resources. **Deviation:** these are given in a `--config` file that the script writes, and not in `tauri.conf.json`, because `tauri-build` copies them on every build, and `cargo clippy` and `cargo test` of `ui` would fail without them. The setup file is `whatfilled-<tag>-windows-x64-setup.exe`, and `SHA256SUMS.txt` has two lines.
- **Licences of the installer itself.** NSIS 3.13, Tauri's NSIS plugin `nsis_tauri_utils` 0.6.1 and `tauri-bundler` 2.11.1 are in `uninstall.exe` and the setup file. Their texts are in `scripts/licences/installer/`, and are installed under `licences\installer\`. The zip doesn't have them, as it has nothing of the installer.
- **`scripts/try-installer.ps1`,** for the new `install` job in `release.yml` (`windows-2025`, after `build`): installs with `/S`, checks the three programs, `uninstall.exe`, the licences, the Start menu entry and where it leads, that there is no desktop shortcut, and the uninstall entry. Then `try-window.ps1 -Read C` on `C:\Program Files\WhatFilled`. Then it uninstalls with `/S`, waits, because the uninstaller copies itself away and returns at once, and checks that the folder, both shortcuts, the uninstall entry and the key of the publisher are gone. It times each step. `attest` needs `start` and `install` now, attests the setup file too, and `draft` adds it.
- **A bug that V10 left, found by the trial.** V10's Stage 4 renamed "Read again, or another drive" to "Back to the start", and `scripts/try-window.ps1` still waited for the old name. Only a release runs it, so CI didn't see it. In the first trial, both window jobs waited 300 s for it after C: was read. Fixed. `try-window.ps1` now also says what the window shows when it waits in vain, its own words only and nothing that looks like a path, and whether the helper is running.

**The trial,** `v0.4.0-rc.1` through `workflow_dispatch` on this branch, not `v0.5.0-rc.1`: `package.ps1` takes only a tag of the version in `Cargo.toml`, and 0.5.0 is Stage 4. The third run (`50724526776`) was green in every job.
- `install`: installed in 1.6 s, 135 files of 11,430,756 bytes. In the Start menu, and in the list of programs as 0.4.0. The window read C: of the runner, with the answer after 27.4 s (1.1 GB in 7 days, 8 lines). Uninstalled in 0.5 s, and nothing was left in Program Files, the Start menu, the desktop or the registry.
- `start`, the zip as before: the answer after 21.5 s, and the message without WebView2 in the container.
- The draft had the setup (2,303,894 bytes), the zip (3,285,524 bytes) and `SHA256SUMS.txt`. Downloaded here, both passed `sha256sum --check` and `gh attestation verify`. Setup `7024d9f62dd82700d25f2904a916a04afb336e3bf84e1514616f28c26bb2dbe1`, zip `3e4ed7b75d91be9d4a22b1843bd1ff5a55f48116be8a7752f97e75285dafc4d3`. **The draft was deleted** by its id, because a draft of V9 has the same tag. The two files are kept in `D:\tmp\whatfilled-v11-rc\`, outside the repo, for Stage 3.
- In the second run, `install` was green, and `start` read C: from the zip and still had no answer after 300 s. The third run read it in 21.5 s, with the same code apart from the new text. Not explained, see "After These Stages".

**Local:** `package.ps1` made both files here (setup 2,301,855 bytes, zip 3,070,668), and the script that NSIS gets has the three programs, the licences and the hooks. `cargo clippy` and `cargo test` of `ui` pass with the new `tauri.conf.json` (30 tests). The setup file was not run here: that is Stage 3, with Charlie at the admin prompt.

**Not filed:** the timeout of the second run fails the filing test, because the next release runs the same job, and a second timeout would show there. It goes under "After These Stages". The old trial drafts `v0.2.0-rc.1`, `v0.3.0-rc.1` and `v0.4.0-rc.1` of earlier logs are still on GitHub, and were not touched.

---

# Stage 3 — Tried Here, and the winget Manifest

```
1. With Charlie: install the rc draft's installer on this PC. Accept the prompt, open
   WhatFilled from the Start menu, read C:, read again, close it. Then uninstall it from
   Windows' settings, and check that Program Files, the Start menu and the uninstall list
   have nothing of it left. Note the prompts Windows showed, and how long each step took.
2. Search the install folder and %LOCALAPPDATA% for names from C: after closing, as V3 did
   for the temporary folder. There should be none.
3. Write the manifests in scripts/winget for 0.5.0: InstallerType nullsoft, Scope machine,
   the setup .exe, and the WebView2 dependency as before. Run winget validate. Do NOT
   submit anything.

Verify: the walkthrough's notes in the report; the search found no names; winget validate
passes. Report what Windows showed that a first user would find strange.
```

## Stage 3 Report

**Charlie installed the rc's setup on this PC, read C: and read again with it, and uninstalled it from Windows' settings. Nothing of it was left, and nothing that was searched had a name from C: that WhatFilled wrote. The winget manifests are for 0.5.0 and the installer now, and pass `winget validate`. Nothing was sent.**

The setup was `whatfilled-v0.4.0-rc.1-windows-x64-setup.exe` from Stage 2's trial (`7024d9f6…`, checked against its `SHA256SUMS.txt`). An earlier session had installed it at 21:48 and left no notes. So I removed that install first, with `uninstall.exe /S` and one admin prompt (2.9 s, and nothing was left), and the walkthrough started from nothing.

**The walkthrough, 2026-12-20:**
- **Install.** The setup was started at 22:31:49. Windows showed one admin prompt, **"Unknown publisher"**, and no SmartScreen warning, as the file came from this disk and not from a browser. The last file was written at 22:31:53, so the prompt, the installer's pages and the copying took about 4 s together. The window started at 22:31:56, from the installer's last page. It wrote 135 files of 11,430,756 bytes to `C:\Program Files\WhatFilled`, the same as in CI, and "WhatFilled" in the Start menu. There was no desktop shortcut, for this user or for all users, and no new folder in `%LOCALAPPDATA%`.
- **Read C: and read again.** Charlie read C:, then read again, which said that about 45 MB had arrived since the first reading. Charlie: "looked good". Only one reading was timed: the helper ran from 23:37:57 to 23:38:12, 14.3 s from its start to its end. My process logger had a gap from 23:12 to 23:37, so that was probably the second reading, but it isn't certain. The window was closed with its X at 23:38:55, and no WhatFilled program was left running.
- **Uninstall** from Settings > Apps. Windows asked for admin, and Tauri's uninstaller opened a window of its own, with its pages. Afterwards there was nothing in `C:\Program Files\WhatFilled`, no Start menu entry, no key under `HKLM\…\Uninstall\WhatFilled` or under HKCU, no `HKLM\Software\Charlie Ramus`, and nothing with "whatfilled" or "charlieramus" in its name in `%LOCALAPPDATA%`, `%APPDATA%` or `%ProgramData%`.
- **What a first user would find strange:** Charlie found nothing strange. What I would point out: "Unknown publisher" at install, until it is signed (`LIMITS.md` already says so), and the uninstaller's window. Tauri's uninstaller offers "Delete the application data", and WhatFilled has none. The hook in `installer.nsh` deletes its one key whether that box is ticked or not, so the box changes nothing.

**The search for names (2.).** After the window was closed, and before the uninstall: 152 names from C:, the four page, swap and hibernation files and the 146 largest files of 10 characters or more in Downloads, Documents, Videos and Desktop. Searched in UTF-8 and UTF-16 in 4,226 files: every file in `%LOCALAPPDATA%` (except Claude's own temporary folder) that was written after the setup started, up to 64 MB each, and the install folder. **One file matched:** `%LOCALAPPDATA%\Microsoft\Windows\Caches\{3DA71D5A-…}.db` had the name of a file in Downloads. That folder is Windows' own index cache, which follows what Explorer and the search index see. WhatFilled doesn't write there. **The install folder itself was not surely searched:** the search listed it while Charlie was uninstalling, with an error, so its files may not be among the 4,226. Its newest file, at 22:33, was from 22:31:53, but it was not looked at again after reading. **No folder of WhatFilled or of WebView2 for it** (`io.github.charlieramus.whatfilled`) was made in `%LOCALAPPDATA%`.

**The winget manifests (3.),** `scripts/winget/`, version 0.5.0: `InstallerType: nullsoft`, `Scope: machine`, `ElevationRequirement: elevatesSelf` (the setup asks for admin itself), silent and interactive, `UpgradeBehavior: install`, `ProductCode` and `AppsAndFeaturesEntries` "WhatFilled" by "Charlie Ramus", as in the registry above, and `Microsoft.EdgeWebView2Runtime` as before. The URL is that of the v0.5.0 setup. **`InstallerSha256` is all zeros, on purpose,** with a comment: the real one comes from the public release in Stage 4. The description now says to start it from the Start menu, that the command is in the install folder and not on the PATH, and that installing asks for admin. The aliases and `ArchiveBinariesDependOnPath` of the zip are gone. `winget validate --manifest scripts/winget` (winget 1.30.320): "Manifest validation succeeded", with the usual note that the WebView2 dependency was not checked. **Nothing was sent to winget.**

**Checks:** `winget validate` passes. The walkthrough is above. No code changed, so no Rust, demo or browser checks were run for this stage.

**Not filed:** the timings are from one run on one PC, and one of them is unsure. That fails the filing test and goes under "After These Stages".

---

# Stage 4 — Coherence and the Release

```
1. Version 0.5.0 everywhere Cargo.toml and tauri.conf.json have one.
2. README.md: the installer is the first download, the zip the second, and what each one
   writes. LIMITS.md: what the installer leaves, and that it asks for admin once. The
   download line of the demo, if it names the zip.
3. NOW.md: V11 in the table; "New in v0.5.0" for read again and the installer; "Next" is
   the winget request and then SignPath. PLAN.md only if its build order is wrong.
4. Tag v0.5.0, which makes the draft. If the second person's test has not happened, stop
   at the draft and say so. Charlie publishes it.
5. After Charlie publishes: download both files from the public release, check them
   against SHA256SUMS.txt and with gh attestation verify. Fill in the real checksum in the
   winget manifest. The request to winget is sent only on Charlie's word, by Charlie.

Verify: cargo test --workspace, clippy, the demo build, node --test and the browser test,
all green; CI and fuzzing green on the tag. Report the checksums and attestation results.
```

## Stage 4 Report

**Done up to the tag: version 0.5.0, the documents and `NOW.md`, and every check green here. Items 4 and 5 wait. The test with a second person has still not happened, and as in V9 the tag is made on `main` after the merge, on Charlie's word. So nothing is tagged, drafted or published yet.**

**1. Version 0.5.0** in both workspaces (`Cargo.toml`, `ui/Cargo.toml`) and in every dependency on our own crates, 12 `Cargo.toml` files in all. `tauri.conf.json` has no version of its own and takes the one from Cargo. In all three lock files, only our own entries changed: 6 in `Cargo.lock`, 8 in `ui/Cargo.lock`, and 2 in `crates/ntfs/fuzz/Cargo.lock`.

**2. The documents**
- **`README.md`, "Download":** the installer comes first, then the zip, with what each one writes. The installer writes the three programs, the licences and `LIMITS.md` in `C:\Program Files\WhatFilled`, a Start menu entry and an entry in the list of programs, and nothing on the desktop or the PATH. The zip writes only what is extracted. Checking covers both files, and the example of `gh attestation verify` names the setup of v0.5.0. The steps are now: SmartScreen and then "Unknown publisher" for the installer, "Unblock" for the zip. Where the helper may be when its prompt comes, and how to start the command from Program Files. "Build it yourself" says that `package.ps1` makes both, with tauri-cli 2.13.1.
- **`LIMITS.md`:** a new point, that the installer asks for admin once and why, what it writes outside its folder and that all of it is removed on uninstall, as tried here, and that "Delete the application data" changes nothing.
- **The demo's download line** ("Get it for your own drive", `ui/demo/top.html`) leads to Releases and doesn't name the zip, so it stays.

**3. `NOW.md`:** V11 is in the table, with its path in `updatelogs/archive/` and that v0.5.0 is not tagged. "New in v0.5.0" has the installer, with what Stage 3 found here. Under "Open", read again by hand is half done, and there are points for the winget manifest and the uninstaller's box. "Next": the second person, then the tag and the checksum on Charlie's word, then the winget request. SignPath comes after that, as before. `PLAN.md` needed no change: its build order says "read again and compare, an installer, and then winget".

**4. The tag, 5. after publishing: not done.** The draft of v0.5.0 is made by tagging `v0.5.0` on the merge commit. Then Charlie publishes it after the test. Then the downloads are checked, and the setup's checksum goes into `scripts/winget/CharlieRamus.WhatFilled.installer.yaml` in place of the zeros. Nothing went to winget.

**Checks, here:** `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo deny check` for both workspaces, the WebAssembly build, 215 tests with Rust (185 and 30), the demo build (605,241 bytes of WebAssembly, 153,376 as a download), 29 tests with `node --test`, and the browser test in Chrome 159 (12 pass). All green. The chromedriver that Stage 1 installed was gone, so a matching one, 159.0.8154.107, was downloaded from Chrome for Testing into a temporary folder. **CI and fuzzing on the tag can't be reported:** there is no tag yet. CI runs on the push of this branch and of the merge.

**Not filed:** nothing new. The residues are under "After These Stages".

---

# After These Stages
- WhatFilled installs like any other program, and v0.5.0 brings read again and compare to people.
- **Next:** the winget request on Charlie's word, then SignPath once some people use it (`NOW.md`). The USN journal and the backup checker stay deferred (`PLAN.md`).
- Residue goes here, not into tickets: wait times, prompts and the exact files the installer writes, as measured once.
- Stage 2: in one trial run (`50721712106`), the `start` job had no answer from C: after 300 s, with the window from the zip. In the next run, the same job read it in 21.5 s. `try-window.ps1` now says what the window shows when this happens. Seen once.
- Stage 3: installed here in about 4 s, one prompt "Unknown publisher", 135 files of 11,430,756 bytes. One reading of C: from the installed program, timed at 14.3 s for the helper, probably read again. Timing it was cut short by a gap in the logger. Measured once.
- Stage 3: Tauri's uninstaller offers "Delete the application data", which changes nothing for WhatFilled, because the hook deletes its one key either way. Charlie found nothing strange.
- Stage 2: the trial drafts `v0.2.0-rc.1`, `v0.3.0-rc.1` and `v0.4.0-rc.1` of earlier logs are still on GitHub. Only Charlie can see them.
