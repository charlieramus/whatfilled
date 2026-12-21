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

_In progress (red)._ Built here, not yet tried in CI.
- **Done:** NSIS through Tauri's bundler (`ui/app/tauri.conf.json`, `ui/app/installer.nsh`), `scripts/package.ps1` makes `whatfilled-v0.4.0-windows-x64-setup.exe` (2,301,855 bytes) beside the zip and puts both in `SHA256SUMS.txt`, `scripts/try-installer.ps1`, and the `install` job, attestation and draft in `.github/workflows/release.yml`.
- **Not yet checked:** the trial draft and the new job. The trial is `v0.4.0-rc.1` through `workflow_dispatch`, because `package.ps1` takes only a tag of the version in `Cargo.toml`, and 0.5.0 is Stage 4.
- **Next step:** `gh workflow run release.yml --ref updatelog/v11 -f tag=v0.4.0-rc.1`, read the `install` job's output, check the draft's checksums and `gh attestation verify` for both files, then delete the draft.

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

_Pending._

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

_Pending._

---

# After These Stages
- WhatFilled installs like any other program, and v0.5.0 brings read again and compare to people.
- **Next:** the winget request on Charlie's word, then SignPath once some people use it (`NOW.md`). The USN journal and the backup checker stay deferred (`PLAN.md`).
- Residue goes here, not into tickets: wait times, prompts and the exact files the installer writes, as measured once.
