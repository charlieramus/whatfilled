charlie

# WhatFilled — v1 1/3: The NTFS Parser
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` first, then `PLAN.md`. This is a new repo with no code yet. WhatFilled shows what arrived on a Windows drive and when, on the first run, with no earlier scan. Everything it shows comes from one place: the **Master File Table (MFT)**, NTFS's index of every file. This log builds the code that reads it. It is log 1 of the v1 set (V1 parser → V2 command line and first release → V3 window, live demo and launch).

**The parser = a pure library: bytes of an NTFS volume in, a list of files with sizes, paths and dates out.**

This log builds only that library and the proof that it is right. It does **not** open a live drive, ask for admin, print a report, or draw anything. The live drive, the admin helper and the `whatfilled` command are V2. The window and the demo are V3.

## Decisions
- **Own parser:** no NTFS crate, and no code taken from DiskRoot or TreeMap-Disk-Visualizer. Work from public NTFS documentation and our own test volumes. An existing crate may be used later as a cross-check, never as a dependency.
- **Who writes what:** Stages 3, 4 and 5 are **Charlie's to write by hand**, because the parser is the part this project exists to show. In those stages Claude writes the types and the failing tests, explains the format, and reviews. **Claude does not write the parsing code**, and the stage report stays `_Pending._` until Charlie's code passes. Claude does Stages 1, 2, 6 and 7 in full.
  **Changed by Charlie on 2026-12-18, before any parsing code existed:** Claude writes the parsing code in Stages 3, 4 and 5 as well. Charlie also agreed that Claude makes the parser fixes in Stage 6 (step 4 there says Charlie does). The stage headings and prompts below are kept as first written; each report says who wrote what.
- **Shape:** one crate, `crates/ntfs` (package `whatfilled-ntfs`). It reads through a small "give me these bytes at this offset" trait, so a test image, a live drive and a browser demo can all feed it.
- **Lean:** zero runtime dependencies and `#![forbid(unsafe_code)]` in the parser. It must also build for `wasm32-unknown-unknown`, because the V3 demo runs this same code. Every dev-dependency gets a one-line reason in `DEPENDENCIES.md`.
- **Dates:** keep both creation dates NTFS stores (`$STANDARD_INFORMATION` and `$FILE_NAME`) and the modified date. Unzip tools and installers often rewrite the first one. V2 decides how to turn them into "arrived"; this log only has to report them correctly.
- **Sizes:** report both logical size and size on disk. They differ for sparse and compressed files.
- **Journal:** the USN journal is out of v1. It records no sizes, and its history may be short.
- **Privacy:** test volumes contain made-up files only. Nothing read from a real drive is ever committed.
- Between a medium feature and a large one: seven stages.

---

## Before Stage 1 (Charlie, once)
- Install Rust and the Microsoft C++ Build Tools (a multi-GB download):
  `winget install Rustlang.Rustup`
  `winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"`
- Create an empty GitHub repo named `whatfilled`, then commit these planning files to `main` and push.
- Open a new terminal and check that `cargo --version` works.

---

# Stage 1 — Repo Foundation

```
Set up the repo so that the first line of parser code lands in a clean, checkable place.

1. Create a Cargo workspace with one library crate at crates/ntfs, package name
   whatfilled-ntfs. Forbid unsafe code. Deny unwrap, expect, panic and unchecked indexing in
   library code through clippy lints (tests may use them). Commit Cargo.lock.
2. Add LICENSE (MIT) and a README that says only what is true today: what the tool will do,
   that nothing is released yet, and the promises (read-only, no deleting, no accounts,
   no telemetry). Include a "Won't do" list taken from PLAN.md.
3. Add LIMITS.md with the known ways the answer can be wrong, taken from PLAN.md, and
   DEPENDENCIES.md with one row per dependency and why it is there.
4. Add a GitHub Actions workflow: format check, clippy with warnings as errors, and tests on
   Windows and Linux; a wasm32-unknown-unknown build of the parser; and cargo-deny for
   licences and advisories. Pin third-party actions to commit hashes and give the workflow
   read-only permissions. Run independent jobs in parallel.
5. Add a .gitignore that blocks build output and all disk images except those under
   crates/ntfs/tests/fixtures.

Verify: cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test;
cargo build -p whatfilled-ntfs --target wasm32-unknown-unknown; cargo deny check. After the
push, report the CI result for each job. Confirm the parser has zero runtime dependencies
with cargo tree -e normal.
```

## Stage 1 Report

**Done by Claude.** The repo is a Cargo workspace with one empty library crate. No parsing code exists yet.

- **Crate:** `crates/ntfs` (package `whatfilled-ntfs`, edition 2024, `publish = false`). `src/lib.rs` forbids unsafe code and denies `unwrap`, `expect`, `panic!` and unchecked indexing. It also denies `todo!`, `unimplemented!` and `unreachable!`, because Stage 3 needs a lint to make an exception to. `clippy.toml` exempts unit tests. `Cargo.lock` is committed.
- **Documents:** `LICENSE` (MIT), `README.md` (nothing released, promises, "Won't do"), `LIMITS.md` and `DEPENDENCIES.md`.
- **CI:** `.github/workflows/ci.yml` runs five independent jobs in parallel: format, clippy, test (Windows and Linux), wasm and deny. Permissions are read-only and both actions are pinned to commit hashes.
- **Ignore rules:** `.gitignore` blocks build output and disk images, except under `crates/ntfs/tests/fixtures`.

**Added beyond the spec:** `rust-toolchain.toml` pins Rust 1.100.1, so a new clippy release cannot break CI by itself. `deny.toml` allows only the MIT licence until a dependency needs another.

**Verify (local, Windows):**

| Check | Result |
|---|---|
| `cargo fmt --check` | Pass |
| `cargo clippy --all-targets -- -D warnings` | Pass |
| `cargo test` | Pass, but there are 0 tests so far |
| wasm32 build | Pass |
| `cargo deny check` (0.22.3) | Advisories, bans, licences and sources ok |
| `cargo tree -e normal` | Only `whatfilled-ntfs`: zero runtime dependencies |

A temporary function using `panic!`, indexing, `unwrap` and `expect` was rejected by clippy on all four, while the same calls in a unit test were accepted. It was then removed. The ignore rules were checked with sample names inside and outside the fixtures folder.

**CI (commit `c86db25`, result added with Stage 2):** format, clippy, test on Windows, test on Linux, wasm and deny all passed.

---

# Stage 2 — Test Volumes With Known Answers

```
Build small NTFS volumes whose contents we know exactly, so the parser is graded against
Windows itself and not against our own assumptions.

1. Write scripts/make-fixtures.ps1. It creates a small virtual disk with diskpart (works on
   Windows Home), formats it as NTFS, fills it with made-up files, records the answers,
   detaches it, and saves just the NTFS volume as a compressed image in
   crates/ntfs/tests/fixtures.
2. Safety: the script works only on the virtual disk file it created itself. It checks that
   the disk it is about to format is that file, stops if anything does not match, and always
   detaches at the end. It needs admin, so Charlie reads it and runs it. Do not run it
   yourself and do not elevate.
3. Cover these cases: an empty file; a tiny file stored inside its own record; a normal file;
   a fragmented file; a sparse file; a compressed file; a file with an alternate data stream;
   a file with two names; a file with enough names to overflow one record; deep folders;
   names in other scripts and with emoji; a deleted file; a renamed file; and a file whose
   creation date was set back to 2019.
4. Record the answers from Windows' own APIs and fsutil at creation time, in a manifest
   beside the image: path, logical size, size on disk, dates, and number of names. Never
   produce the manifest with our parser.
5. Add a test helper that loads an image and its manifest, and a test that the image opens
   and starts with an NTFS boot sector. Keep the compressed fixtures under 2 MB in total.

Verify: Charlie runs the script once as administrator and confirms the virtual disk is gone
afterwards; cargo test on Windows and in CI; list every case and the manifest row that covers
it. If Windows would not produce a case (for example, the fragmented file came out in one
piece), say so and cover it with hand-built bytes in Stage 4.
```

## Stage 2 Report

**Scripts and tests by Claude. Charlie ran the script as administrator.** It finished without warnings. Afterwards only the PC's own drive was attached and the temporary folder was gone.

**What was made**
- `scripts/make-fixtures.ps1` creates, formats and detaches the virtual disk. `scripts/fixture-files.ps1` makes the files and the manifest. `scripts/fixture-tools.cs` holds the Windows calls.
- `crates/ntfs/tests/fixtures/basic.ntfs.gz` (351,060 bytes; 32,440,320 unpacked) and `basic.tsv` (the manifest).
- `crates/ntfs/tests/common/mod.rs` loads both. `crates/ntfs/tests/fixtures.rs` checks that every case is really there.

**Safety:** diskpart picks the disk by file name, never by number. Before each step that writes to the disk, the script checks the disk's file, type and size, that Windows does not run from it, and that it was not there before. The virtual disk is filled with zeros before use. The image is not saved if it contains the user name, PC name or account number; a separate search afterwards also found none, and no PC-specific account IDs.

**Where the answers come from:** Windows calls, made after the disk was attached again as read-only, so nothing could change between the answers and the image. Size on disk is the number of clusters Windows reports as allocated.

| Case | Path in the manifest | What shows it |
|---|---|---|
| Empty | `sizes\empty.txt` | 0 bytes, 0 pieces |
| Inside its record | `sizes\tiny.txt` | 100 bytes, 0 pieces |
| Normal | `sizes\normal.bin` | 100,000 bytes, 102,400 on disk |
| Fragmented | `sizes\fragmented.bin` | 6 pieces, not sparse |
| Sparse | `sizes\sparse.bin` | 8,388,608 bytes, 65,536 on disk |
| Compressed | `sizes\compressed.bin` | 262,144 bytes, 147,456 on disk |
| Alternate data stream | `names\with-stream.txt:extra` | 20,000 bytes of its own |
| Two names | `names\first-name.txt`, `names\second-name.txt` | Same record, 2 names |
| Names overflow one record | `names\many\link-01…` to `link-30…` | Same record, 30 names; fsutil shows an attribute list |
| Deep folders | `deep\level-01\…\level-30\bottom.txt` | 31 folders |
| Other scripts | Japanese, Arabic and Czech names in `names` | 3 rows |
| Emoji | `names\📁 🎉.txt` | Two UTF-16 units per emoji |
| Deleted | `history\deleted.bin` | Marked `gone` |
| Renamed | `history\before-rename.txt` → `after-rename.txt` | Old path `gone`, new path present |
| Set back to 2019 | `history\set-back-to-2019.txt` | `created` is in 2019, `first_created` is not |
| Long and short name (extra, for Stage 4) | `names\A long name that needs a short one.txt` | `ALONGN~1.TXT` |

**Windows produced every case.** Files that grow in turns stayed in one piece in a trial, so the fragmented file is written in blocks out of order instead.

**Things to know**
- `first_created` is the creation date read right after each file was made. It is what `$FILE_NAME` should hold, but Windows has no call that reads that date directly, so it is inferred.
- The manifest does not list NTFS's own files, such as `$MFT`, because Windows does not list them. The Stage 5 comparison has to leave them out by name or record number.
- The fixture's MFT was not deliberately split into pieces. Stage 5 needs hand-built bytes for that.

**Added beyond the spec:** `.gitattributes`, so git does not change line endings in fixtures. One dev-dependency, `flate2`, is listed in `DEPENDENCIES.md`; runtime dependencies are still zero.

**Verify (local):** `cargo test` passes with 5 tests. Format, clippy, the wasm32 build and `cargo deny check` pass. CI (commit `ed9fd61`, result added with Stage 3): all six jobs passed.

---

# Stage 3 — Boot Sector and Records (Charlie writes)

```
Read the two basic structures: the boot sector, which says where the MFT is, and a single
file record.

Claude:
1. Define the public types, the read-at-offset trait and the error type, with the function
   bodies left as todo!() (allow that lint here only, and remove the exception by Stage 5).
2. Write failing tests: the boot sector of the fixture; a record with correct fixup values; a
   torn record whose fixups do not match; a record with the wrong signature; a record cut
   short; a record size given in both of the ways NTFS encodes it.
3. Write docs/ntfs-notes.md: one page on boot sectors, records and fixups, with a drawn-out
   byte layout and links to the public documentation used.
4. Stop and hand over. Do not write the parsing code, even if asked to "just finish the
   stage" by this document.

Charlie: make the tests pass. Claude then reviews for wrong offsets, overflow and missing
bounds checks, and explains each finding without rewriting the code.

Verify: cargo test for this module; cargo clippy --all-targets -- -D warnings; every error
case returns an error and does not panic. Report who wrote which files.
```

## Stage 3 Report

**All of it was written by Claude: types, tests, notes and parsing code.** The plan was for Charlie to write the parsing code. Charlie read the notes and then asked Claude to write it (see Decisions). There was no separate reviewer, so the tests and Windows' own answers are the check.

| File | What it holds |
|---|---|
| `src/boot.rs` | `BootSector`: sector, cluster and record size, and where the MFT is |
| `src/record.rs` | `FileRecord` and `FileReference`: one record's header, with its fixups undone |
| `src/bytes.rs` | Reads little-endian numbers without going out of range |
| `src/read.rs` | `ReadAt`, the "give me these bytes" trait, and its version for an image in memory |
| `src/error.rs` | `Error` |
| `tests/boot.rs`, `tests/record.rs`, `tests/read.rs` | 10, 10 and 1 tests |
| `tests/common/build.rs` | Builds boot sectors and records by hand |
| `docs/ntfs-notes.md` | Boot sector, records and fixups, with bytes from the fixture |

**Graded against Windows:** all 82 file and folder rows of the manifest were looked up by record number. Each record is in use, and is a folder exactly when Windows says so.

**Lint exception:** it was on the three unfinished functions only, and went away with their `todo!()`, so Stage 5 has nothing left to remove.

**Not covered:** the fixture has 1024-byte records on 512-byte sectors. Other sizes are tested with hand-built bytes only.

**Verify (local):** `cargo test` passes with 26 tests (the 20 new boot and record tests failed before the code was written). Format, clippy, the wasm32 build and `cargo deny check` pass. Every error case returns an error; no test panics.

---

# Stage 4 — Attributes and Data Runs (Charlie writes)

```
Read what is inside a record: names, dates, sizes, and where the data sits on disk.

Claude:
1. Write failing tests for: standard dates; file names, including which of a long and a short
   name to keep; data held inside the record; data held outside it; run lists with negative
   offsets and with sparse gaps; compressed and sparse sizes; named streams; and attribute
   lists that continue in other records.
2. Add hand-built byte cases for anything Stage 2 could not get Windows to produce.
3. Extend docs/ntfs-notes.md with attributes, run lists and attribute lists.
4. Stop and hand over, as in Stage 3.

Charlie: make the tests pass. Claude reviews in the same way. Pay most attention to run
lists, where an offset is relative to the previous run, and to attribute lists that point to
themselves or to each other, which must end in an error and never loop.

Verify: cargo test; cargo clippy --all-targets -- -D warnings; logical size and size on disk
match the manifest for the sparse, compressed and fragmented files.
```

## Stage 4 Report

**All of it was written by Claude** (see Decisions). The code and tests were written together, so these tests were not seen failing first.

| File | What it holds |
|---|---|
| `src/attribute.rs` | Goes through the attributes of a record, in the record or outside it |
| `src/runs.rs` | `parse_runs`: run lists, with negative distances and gaps |
| `src/values.rs` | Dates, file names and the lines of an attribute list |
| `src/volume.rs` | `Volume::file`: everything about one file, also when it continues in other records |
| `tests/runs.rs`, `tests/file.rs` | 6 and 15 tests |
| `tests/common/build.rs` | Now also builds attributes and whole small volumes |
| `docs/ntfs-notes.md` | Attributes, run lists and attribute lists, with bytes from the fixture |

**Graded against Windows:** every manifest row with a record number was compared. Both sizes, the created and modified dates, the number of names, the flags and the number of pieces all match exactly, and so does the second created date wherever the manifest has one. This includes the sparse, compressed and fragmented files, and the file with 30 names.

**Real cases, not only hand-built ones:** Windows gave the fragmented file negative distances, and stored the attribute list of the 30-name file outside its record.

**Attribute lists cannot loop.** Another record is only accepted if it names this file as its base and has no list of its own. A list that names itself, and two records that point at each other, both end in an error.

**The reason for every refusal was printed and checked by eye**, so the bad cases fail for what they are meant to test.

**Choices to know about**
- A name with invalid Unicode, which Windows allows, gets U+FFFD in place of the bad part.
- A short name is dropped if the file also has a long one, and kept if it has nothing else.
- For now a record is found by counting from the start of the MFT. Stage 5 handles an MFT in several pieces.

**Verify (local):** `cargo test` passes with 47 tests. Format, clippy, the wasm32 build and `cargo deny check` pass.

---

# Stage 5 — From Records to a File List (Charlie writes)

```
Walk the whole MFT and return every live file once, with its full path.

Claude:
1. Write the failing end-to-end test: parse the fixture and compare every file against the
   manifest, both ways, so a missing file and an invented file both fail.
2. Write failing tests for: an MFT that is itself in several pieces; a parent folder that no
   longer exists; a parent reference that is out of date; folders that form a loop; a file
   with several names, listed with all its names but counted once in the total.
3. Stop and hand over, as in Stage 3.

Charlie: make the tests pass. Files whose parent is missing are kept under a clearly named
"unknown location" group and never dropped silently. Records that cannot be read are counted
and returned with the result, so a later screen can say "12 records could not be read".

Claude, afterwards: add examples/list.rs, which prints the files in an image as
tab-separated text, for checking by eye.

Verify: cargo test, with the manifest matched exactly (no tolerance); total size on disk
equals the manifest total with hard links counted once; no todo!() left and the Stage 3 lint
exception removed; the wasm32 build still passes.
```

## Stage 5 Report

**All of it was written by Claude** (see Decisions). The code and tests were written together, so these tests were not seen failing first. Deliberate bugs were used instead, see below.

| File | What it holds |
|---|---|
| `src/listing.rs` | `Volume::list`, and full paths for every name of a file |
| `src/volume.rs` | Now finds the MFT through its own record, so it can be in several pieces, and reads it 1 MB at a time |
| `examples/list.rs` | Prints an image's files as tab-separated text |
| `tests/list.rs` | 11 tests |

**The result:** the list matches the manifest exactly, both ways. No path is missing, none is invented, and every record number, size, date and number of names is equal. Total size on disk matches too, with hard links counted once. No record of the fixture was unreadable.

NTFS's own files (`$MFT`, `$LogFile` and so on) are in the list but not in the manifest, because Windows does not show them. The comparison leaves out paths that start with `$`, and the top folder.

**How the awkward cases end**
- **Missing, reused or deleted parent folder, or a parent that is a file:** kept under `<unknown location>`.
- **Folders that form a loop:** each of them goes to `<unknown location>`, with its files still in it.
- **A file with no name:** kept as `<record N has no name>`. NTFS's own reserved records are the exception and are left out.
- **Unreadable records:** returned with their number and the reason. One bad sector costs one record, not the whole list.

**Do the tests notice mistakes?** Four bugs were put into a scratch copy, one at a time. Reading distances as never negative failed 5 tests, keeping short names failed 5, and accepting out-of-date parents failed 2. Without the loop handling the tests never finished, so that one shows up as a hang.

**Not covered by a real volume:** an MFT in several pieces, and all the damaged cases, use hand-built images.

**Left for Stage 6:** the volume size in the boot sector is trusted. A malicious image could claim a huge MFT and make the listing run almost for ever.

**Beyond the spec:** `README.md` and `NOW.md` said that there was no parser, so both were corrected now and not in Stage 7. `docs/ntfs-notes.md` has a new section on paths.

**Verify (local):** `cargo test` passes with 58 tests. Format, clippy, the wasm32 build and `cargo deny check` pass. No `todo!()` and no lint exceptions are left in the library. CI passed for Stages 3 and 4.

---

# Stage 6 — Broken and Hostile Input

```
A disk can be damaged, and a disk image can be malicious. The parser must return an error or
a partial result, and never crash, hang or use unbounded memory.

1. Add cargo-fuzz targets for a single record, a run list and a whole small volume, seeded
   from the fixtures. Run them in CI on Linux: a short run on every push and a longer one on
   a weekly schedule.
2. Add deterministic tests that cut the fixture short at many points and flip bytes across
   the boot sector and records. Keep them fast enough to run on every push.
3. Put explicit limits on every size and count that is read from disk before memory is
   reserved for it.
4. When the fuzzer finds a bug in Charlie's parser, save the input as a regression test and
   describe the cause. Charlie makes the fix.

Verify: cargo test; each fuzz target runs for at least 15 minutes with no crash (run the
targets at the same time if the machine has the cores to spare); report the number of inputs
tried, every bug found, and the test that now covers it.
```

## Stage 6 Report

**All of it was written by Claude**, the parser fixes too (see Decisions).

| File | What it holds |
|---|---|
| `fuzz/` | Three fuzz targets (`record`, `runs`, `volume`), and `seeds.rs`, which makes their first inputs from the test volume |
| `.github/workflows/fuzz.yml` | A minute per target on every push, half an hour every week |
| `tests/hostile.rs` | 10 tests: malicious volumes, the fixture cut short, and the fixture with single bytes changed |
| `tests/memory.rs` | 1 test: six malicious volumes may use at most 3 MB each |
| `docs/fuzzing.md` | How to run the fuzzer, and what to do when it finds something |

**Fuzzing (local, Windows):** each target ran for 15.5 minutes, all three at the same time, on the final code. No crash, no hang, and nothing over the limits of 10 seconds and 1 GB.

| Target | Inputs tried | Most memory, fuzzer included |
|---|---|---|
| `record` | 8,775,345 | 453 MB |
| `runs` | 8,804,733 | 520 MB |
| `volume` | 138,971 | 449 MB |

`volume` is much slower, because each input is a whole volume.

**Bugs in the Stage 5 parser, and the test that covers each.** To be sure that they were real, the new tests were also run on the Stage 5 code:

| Bug | On the Stage 5 code | Test |
|---|---|---|
| An MFT that claims to go past the end of the image was believed | Accepted 2^42 records in a 1 MB image; 193 MB of memory for a smaller claim | `an_mft_that_goes_past_the_end_of_the_image_is_refused`, `memory.rs` |
| An MFT could use the same clusters again and again | Accepted | `an_mft_that_uses_the_same_clusters_twice_is_refused` |
| An MFT with a gap was accepted if it had enough other clusters | Accepted | `an_mft_with_a_gap_is_refused_even_if_it_has_enough_clusters` |
| One attribute could be listed thousands of times, and was kept each time | 95 MB | `an_attribute_that_is_listed_twice_is_refused`, `memory.rs` |
| A long attribute list shared by every record was read to its end each time | About 20 seconds for 2000 records in a debug build, now 0.3 | `a_long_list_shared_by_every_record_does_not_take_long` |
| Folders inside each other could make paths far longer than Windows allows | Failed | `paths_longer_than_windows_allows_are_cut` |
| The list kept every file's runs, which it does not need | 25 MB for 2000 files | `memory.rs` |

None of these is a crash. They are all about time, memory, or believing a false claim. No record was kept of which were found by the fuzzer and which by reading the code, so this report does not say.

**Limits:** section 8 of `docs/ntfs-notes.md` lists every number from the disk that has one.

**A change in behaviour:** an image that is cut short inside the MFT is now refused, not listed in part. A bad sector there still costs only the records in it.

**Not covered**
- The two byte-changing tests were not run on the Stage 5 code, because it could run almost without end on them.
- On Windows a failed fuzz check is reported, but its input is not saved. CI runs on Linux and keeps it.
- GitHub runs the weekly job only from `main`, so it starts after this branch is merged.

**Verify (local):** `cargo test` passes with 69 tests. Format, clippy, the wasm32 build and `cargo deny check` pass. CI (commit `5dafbc6`, result added with Stage 7): all six jobs and the three fuzz jobs passed. The fuzz jobs tried 10,708,410 records, 10,485,539 run lists and 108,896 volumes in a minute each.

---

# Stage 7 — Coherence + Verify

```
Check that the parser, the documents and the claims agree with each other.

1. Run the full check set from a fresh clone, not from the working folder.
2. Read README, LIMITS, DEPENDENCIES and docs/ntfs-notes.md against the code. Remove any
   claim the tests do not prove. Add the accuracy result, and the one command that repeats it.
3. Walk through it as a stranger: clone, run the tests, run the list example on the fixture,
   and note anything confusing or missing.
4. Measure how long the parser takes on the largest fixture and how much memory it uses.
   Record the numbers as a starting point for V2. Do not publish them as drive-scan speeds.
5. Update NOW.md: move the parser into the working list, record open problems, and point to
   V2 (command line, admin helper, "arrived" and "may have grown", first release).

Verify: cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test; the wasm32
build; cargo deny check; all CI jobs green. Report anything that was skipped and why.
```

## Stage 7 Report

**Done by Claude.** No parser code changed in this stage.

**1. Fresh clone** (commit `5dafbc6`, cloned from GitHub into an empty folder): format, clippy, all 69 tests, the wasm32 build, `cargo deny check` and the `list` example pass. `cargo tree -e normal` shows only `whatfilled-ntfs`: zero runtime dependencies.

**2. Documents against the code**

| Document | Result |
|---|---|
| `docs/ntfs-notes.md` | The bytes shown for the boot sector, record 38 and the run list of `fragmented.bin`, and the size of the attribute list of `names\many`, were compared with the fixture. All match |
| `docs/ntfs-notes.md` | It says that an image cut short after the MFT only loses files whose attribute list is in the missing part. No test proved that, so `the_test_volume_cut_short_anywhere` now does |
| `README.md` | Now has the accuracy result and the command that repeats it: `cargo test --test list` |
| `LIMITS.md` | Did not say that the space of folders and NTFS's own bookkeeping is left out of the total. Added |
| `DEPENDENCIES.md` | Said that *every* dependency has a row, but only the ones we chose do. Also did not say that the `list` example uses `flate2`, or that the licence check leaves out the fuzz package. Corrected |

**The accuracy result:** all 82 paths and one alternate data stream of the test volume (52 files and folders) match Windows exactly, with nothing missing and nothing invented.

**3. As a stranger.** Everything in the README worked the first time. Three things were missing and are there now: Rust on Windows needs the C++ Build Tools, the first command downloads a fixed Rust version, and what the columns of the `list` example mean.

**4. Speed and memory**, as a starting point for V2. **These are not drive-scan speeds:** the image was already in memory, so nothing was read from a disk. Release build, Windows, Core i7-1165G7, with a temporary test that is not in the repo.

| Image | Files and folders | Time (median) | Most memory | Memory of the finished list |
|---|---|---|---|---|
| The fixture (the only one, so the largest) | 76, with NTFS's own | 0.19 ms over 2000 runs | 300 KB | 27 KB |
| Hand-built | 24,978 | 70 ms over 15 runs | 18 MB | 8 MB |
| Hand-built | 99,978 | 223 ms over 15 runs | 73 MB | 32 MB |
| Hand-built | 399,978 | 1.5 s over 15 runs | 294 MB | 127 MB |

Memory is without the image itself. The fixture is too small to say anything about a real drive, so the hand-built volumes were added. Times varied by up to a factor of two between runs. Memory grows evenly, at about 770 bytes per file at the peak. A million files would then need roughly 750 MB, which V2 should look at.

**5. `NOW.md`** says that the parser works, lists what V2 has to deal with and what is not proven, and points to V2.

**Skipped:** the fuzzer was not run again by hand, because the parser did not change. CI runs it on this commit.

**Verify (local):** `cargo test` passes with 69 tests. Format, clippy, the wasm32 build and `cargo deny check` pass. CI is green on this commit (`f1b569e`): format, clippy, the tests on Windows and Ubuntu, wasm32, deny, and all three fuzz targets.

---

# After These Stages
- There is a tested NTFS parser with no dependencies, graded against Windows' own answers, that runs on an image, on a drive or in a browser.
- **V2 — command line and first release:** a small read-only admin helper, `whatfilled C: --since 7d`, files that **arrived** kept separate from files that **may have grown**, a comparison with WinDirStat, and unsigned binaries with checksums and build attestations.
- **V3 — window, demo and launch:** Tauri treemap with a time slider, the same parser compiled to WebAssembly for the portfolio demo, and a winget submission.
- Still deferred on purpose (see `PLAN.md`): the USN journal, the backup checker, code signing, and any feature that changes files.
