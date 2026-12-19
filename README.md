# WhatFilled

Your C: drive lost 40 GB and you don't know why. WhatFilled shows what arrived on a Windows drive
and when, on the first run, with no earlier scan. It reads the index of files that NTFS already
keeps.

```
> whatfilled C: --since 7d
C: since Dec 12 15:04

ARRIVED: 48.6 GB in 3,121 files
     39.8 GB  Dec 14            C:\Users\me\Videos\holiday
      6.1 GB  Dec 15 to Dec 18  C:\Games\puzzle
      2.7 GB  Dec 12 to Dec 19  elsewhere in C:\Users\me
Arrived is not the same as "the drive grew by this much". What was deleted or replaced is
not subtracted.

MAY HAVE GROWN: 1 large file, there before and changed since
     24.0 GB  Dec 19  C:\VMs\test.vhdx
These are full sizes and last changes. How much a file grew can't be measured.
```

(A made-up example.)

## Download
You need 64-bit Windows on an Intel or AMD processor, and a drive that uses NTFS, as C: does.

1. Get the zip and `SHA256SUMS.txt` from
   [Releases](https://github.com/charlieramus/whatfilled/releases).
2. **Check it.** WhatFilled is **not signed**, so Windows can't tell you who made it. In PowerShell, in
   the download folder:
   ```
   Get-FileHash whatfilled-*-windows-x64.zip
   ```
   The result must be the same as in `SHA256SUMS.txt`, but capitals don't matter. That only shows that the download is
   complete. With the [GitHub CLI](https://cli.github.com), and a GitHub account to sign in with, you
   can also check that this repo's own release workflow built it:
   ```
   gh attestation verify whatfilled-v0.1.0-windows-x64.zip --repo charlieramus/whatfilled
   ```
3. Right-click the zip, choose Properties, tick **Unblock**, and then extract it. Keep both programs
   in the same folder. Without "Unblock", Windows first shows a blue window, "Windows protected your
   PC", which it does for every unsigned program from the internet. There, "More info" and "Run
   anyway" go on.
4. Right-click an empty spot in that folder, choose "Open in Terminal", and run:
   ```
   .\whatfilled C: --since 7d
   ```

Windows then asks whether to run `whatfilled-helper.exe` as admin, and says **"Unknown publisher"**,
because it is not signed. Before you accept, check that the name is right and that the file is in the
folder where you put it ("Show more details"). A drive with 1.9 million files took about half a minute, and up to 800 MB of
memory.

`--since` also takes hours (`24h`) or a date (`2026-12-01`).

## What runs as admin
`whatfilled.exe` runs as a normal user. Only `whatfilled-helper.exe` asks for admin, because
Windows lets nobody else read the index. It opens the drive for reading only, sends back names, sizes and
dates, and exits. It never sends what is in your files. Its
[source](crates/helper/src/main.rs) is short enough to read first.

## Promises
- Read-only. It never changes the drive it looks at.
- No deleting or moving files.
- No accounts.
- No telemetry.

It is not always right. The known ways the answer can be wrong are in
[LIMITS.md](LIMITS.md).

## Won't do
- Deleting or moving files
- Cleanup suggestions
- Syncing or copying
- Duplicate finding
- Accounts
- Telemetry
- AI features
- Background services

## Is it right?
- **On a small test volume**, the list is exactly what Windows reported: all 82 paths and one alternate
  data stream, with the same sizes, sizes on disk, dates and number of names. To repeat that:
  `cargo test --test list`.
- **On one real drive**, with 2 million names, paths, sizes and dates were compared with Windows, except
  in 8 folders that even an admin can't open. Nothing was missing or invented. 39 files, nearly all open in a program, had a newer modified date in
  Windows than on the disk.
- **The total on that drive** was within 0.1% of WinDirStat's, once files with several names are
  counted once. WinDirStat counts every name, and showed 7% more.

That is one drive in one computer. If it is wrong on yours, please
[say so](https://github.com/charlieramus/whatfilled/issues).

## Build it yourself
You need [Rust](https://rustup.rs). On Windows, Rust also needs the Microsoft C++ Build Tools,
which its installer offers to install. The first command downloads the Rust version that this
project uses.

```
cargo build --release
target\release\whatfilled C: --since 7d
```

`cargo test` runs all tests. `scripts\package.ps1` makes the same zip as a release. The parser is a
library of its own, and also reads images of NTFS volumes. This prints everything in one:

```
cargo run -p whatfilled-ntfs --example list -- crates/ntfs/tests/fixtures/basic.ntfs.gz
```

The plan is in [PLAN.md](PLAN.md), and the current state is in [NOW.md](NOW.md).

## Licence
[MIT](LICENSE)
