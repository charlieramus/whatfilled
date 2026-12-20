charlie

# WhatFilled — v0.3.0 1/3: Say What Things Are
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` first, then `PLAN.md`. `v0.2.0` is published. The window and the command show **where** something arrived, but **a path alone often says nothing**: few people know what `hiberfil.sys`, `WinSxS` or `ext4.vhdx` is. The paths come from `crates/arrivals` (`Where`, `Grown`) and `View::details` in `crates/view`. `crates/cli/src/report.rs` and `ui/bridge/src/answer.rs` pass them on. This log is 1 of the v0.3.0 set (V4 say what things are → V5 the biggest day → V6 copy as text, and the release).

**A label = a few fixed words that say what a well-known file or folder is, such as "Windows hibernation file".**

This log builds only the labels. It does **not** build the biggest day (V5), copying or a release (V6). It never says whether something can be deleted: cleanup suggestions are under "Won't do" in `PLAN.md`.

## Decisions
Proposed by Claude. Charlie chose the three features on 2026-12-19, and has not reviewed the details yet.

- **One list in Rust,** as a module of `crates/arrivals`, which the command and the view both use already. No new crate and no dependency. The page gets finished words and has no list of its own.
- **Matched by place, not by name alone.** A label belongs to a path from the top of the drive, such as `Windows\WinSxS`, compared in whole parts and without regard to capitals. One part may stand for any name, for the folder of a user. `D:\stuff\hiberfil.sys` gets no label.
- **A label covers everything in a folder.** If several fit, the deepest one wins. A folder *above* a known one gets none, because it also holds other things.
- **Every entry has a source:** a page by Microsoft or by the maker of the program, noted beside it in the code. Without a source there is no entry. A missing label is fine, and a wrong one is not.
- **Short:** about 25 entries. This is a list of what often fills a drive, not a catalogue of programs.
- **It says what something is, never what to do.** No "safe to delete", no "junk", no "you can".
- **The path always stays.** The label is beside it and never replaces it, so a wrong label can't hide anything.
- **No guessing,** no AI, no lookup on the internet, and nothing is read from inside files.
- **The check on Charlie's real drive is in V6,** together with the other two features, so that one admin prompt is enough.
- Thin feature: three stages.

---

## Before Stage 1 (Charlie, once)
- Review the decisions above.
- Create `updatelog/v4` from `main`. V4, V5 and V6 each get a branch, and each is merged before the next one starts.
- **A merge also updates the public demo.** So the demo shows the labels before `v0.3.0` is out. That does no harm, and the README names the new features only in V6.

No stage of this log needs an admin prompt.

---

# Stage 1 — The List

```
Build the list of labels and the lookup, as pure logic. Nothing is shown yet.

1. Add a module to crates/arrivals with one public function: a path without a drive letter in, as
   Listing::paths gives it, and a label or nothing out. The same lints apply: no panics, no unsafe.
2. Research the entries. These are candidates and not facts, so look each one up, and drop it if the
   maker's own pages don't say what it is:
   - Windows: hiberfil.sys, pagefile.sys, swapfile.sys, Windows\WinSxS, Windows\SoftwareDistribution,
     Windows\Installer, Windows.old, $WINDOWS.~BT, System Volume Information, $Recycle.Bin,
     Windows\MEMORY.DMP, Windows\LiveKernelReports, Windows\Temp
   - For each user: AppData\Local\Temp, AppData\Local\CrashDumps, the folders of WSL and of Docker
     Desktop, the caches of common browsers
   - Programs: ProgramData\Package Cache, Steam's steamapps, caches of graphics drivers
3. Write each label so that somebody who knows no Windows terms understands it, in at most about
   40 characters. Put the source beside it as a comment.
4. Text from the drive is untrusted. Names with strange characters, very long paths and empty parts
   must give "no label" and never an error.
5. It will be asked for up to 200 lines at once, never for every file on the drive. Keep it simple and
   do not build an index.

Verify: cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test; the wasm32 build of
whatfilled-arrivals; cargo deny check. New tests: capitals, the deepest one wins, a folder above gets
none, the same name in another place gets none, a user's folder, hostile names, and no label in the
list contains words of advice. Report the whole list with its sources, and what was dropped and why.
```

## Stage 1 Report

_Pending._

---

# Stage 2 — In the Command and the Window

```
Show the labels everywhere a path is shown as an answer.

1. The command: in both lists of crates/cli/src/report.rs, the label comes after the path, in
   brackets. Update the test of the whole report. It must still fit on one screen of 30 lines.
2. ui/bridge/src/answer.rs: places, files that may have grown, and details get an optional label. It
   is left out where there is none. For a file with several names, use the first one with a label.
3. The page: a quiet line with the label under the path in both lists, and under the title in the
   details. Follow docs/design.md. Use textContent only, as for everything else.
4. The map itself does not change. Its blocks have little room, and a click shows the details.
5. "elsewhere in" a folder gets the label of that folder only if the folder itself is inside a known
   place. Check that the sentence still reads right.
6. crates/made-up: the disk already has hiberfil.sys, pagefile.sys and WinSxS. Add one well-known
   thing that arrived in the last 7 days, so that the demo shows a label without any click. Use real
   folder names only where the label needs them, and keep the made-up names for programs.
7. Look at it in light, dark, a contrast theme and at 360 pixels, with long paths.

Verify: the full check set for both workspaces, the demo build, and node --test for
ui/demo/tests/demo.test.mjs and ui/page-tests/page.test.mjs. The browser test runs on CI. Report how
the report of the command looks now, on the made-up disk.
```

## Stage 2 Report

_Pending._

---

# Stage 3 — Coherence + Verify

```
Check that the labels are right everywhere, and write them down.

1. Run the full check set for both workspaces, and wait for CI and fuzzing.
2. Walk through the demo with the mouse and with the keyboard only. Read every label that shows up as
   if you had never heard of it.
3. Read the list once more for anything that sounds like advice, or that is only true on some
   versions of Windows.
4. LIMITS.md: labels go by the place only, so an unusual setup can make one wrong, and most things
   have none.
5. README.md: the example of the command gets a label. Nothing else yet, because v0.2.0 is still the
   public version.
6. NOW.md: V4 is done, and the labels are in the working list, not released yet.

Verify: the full check set and CI green. Report what was skipped and why.
```

## Stage 3 Report

_Pending._

---

# After These Stages
- The answer to "what filled this drive?" is in words that people know, and not only a path.
- The text that V6 copies has the labels in it, which is why this log comes first.
- **Next:** `UPDATELOGV5.md`, the biggest day.
