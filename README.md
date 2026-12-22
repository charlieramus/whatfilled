# WhatFilled

Your C: drive lost 40 GB and you don't know why. WhatFilled shows when every file on a Windows drive
arrived, on the first run, with no earlier scan. It reads the index of files that NTFS already keeps.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="ui/demo/still-dark.webp">
  <img src="ui/demo/still-light.webp" alt="WhatFilled's window: at the top are the tabs Arrived, Age and Downloaded, with Arrived chosen. 120.0 GB arrived in the last 7 days, and 97.3 GB of 500.0 GB are free. Under that is a button to read the drive again and compare. A map of the drive shows in orange what arrived, and striped in blue what may have grown. Below it is a timeline of 90 days with the last 7 chosen.">
</picture>

**[Try it in your browser](https://charlieramus.github.io/whatfilled/).** That is the same parser and
the same page, on the made-up disk in the picture.

- **Orange** arrived in the period that you choose on the timeline.
- **Striped blue** are large files that were there before and changed since. They may have grown, but by
  how much can't be measured from one scan.
- **Read again** reads the same drive once more while the window is open, and shows what is new, what grew,
  what shrank and what is gone since the first reading, to the byte. Gone files of 1 MB or more are listed
  by name. A file that was only renamed or moved is no change.
- Click a folder to go into it, or a file to see its dates and to show it in Explorer. The lists below the
  map lead there too: by folder, or the **biggest new files** one by one.
- **What kind of files** arrived, such as videos or programs and games. One click lights only that kind on
  the map.
- **Age** colours the same map by how long nothing changed, from green for the last 30 days to dark red for
  more than 2 years. It doesn't say what is unused: Windows' dates can't tell that.
- **Downloaded** shows in teal which files have the mark that browsers and Windows put on files from the
  internet. It is at least that much, because many programs set no mark. It never reads what is in the mark.
- **How full** the drive is, before you read it and beside the answer.
- Under the answer is the **biggest day** of the period. One click shows what arrived on it.
- Well-known files and folders **say what they are**, such as "Windows hibernation file".
- **Copy as text** puts the answer into a message to somebody who can help. You see it first, and can
  take lines out.

## Download
You need 64-bit Windows on an Intel or AMD processor, and a drive that uses NTFS, as C: does.

[Releases](https://github.com/charlieramus/whatfilled/releases) has two downloads, and `SHA256SUMS.txt`:

- **The installer,** `whatfilled-v0.6.0-windows-x64-setup.exe`. It asks for admin once, puts the three
  programs, the licences and `LIMITS.md` into `C:\Program Files\WhatFilled`, and adds **WhatFilled** to
  the Start menu and to the list of installed programs. It puts nothing on the desktop or on the PATH.
  Uninstall it from Windows' settings, under Apps. That removes all of it.
- **The zip,** `whatfilled-v0.6.0-windows-x64.zip`, if you don't want to install anything. It has the
  same programs. Nothing is written anywhere but where you extract it.

1. **Check the download.** WhatFilled is **not signed**, so Windows can't tell you who made it. In
   PowerShell, in the download folder:
   ```
   Get-FileHash whatfilled-*-windows-x64*
   ```
   The result must be the same as in `SHA256SUMS.txt`, but capitals don't matter. That only shows that
   the download is complete. With the [GitHub CLI](https://cli.github.com), and a GitHub account to sign
   in with, you can also check that this repo's own release workflow built it:
   ```
   gh attestation verify whatfilled-v0.6.0-windows-x64-setup.exe --repo charlieramus/whatfilled
   ```
2. **The installer:** start it. Windows first shows a blue window, "Windows protected your PC", which it
   does for every unsigned program from the internet. There, "More info" and "Run anyway" go on. Then it
   asks for admin, says **"Unknown publisher"**, and installs in a few seconds. Start WhatFilled from the
   Start menu.

   **The zip:** right-click it, choose Properties, tick **Unblock**, and then extract it. Keep the programs
   in the same folder. Without "Unblock", Windows shows the same blue window when it starts. Start
   `whatfilled-window.exe`.
3. Choose a drive.

Windows then asks whether to run `whatfilled-helper.exe` as admin, and says **"Unknown publisher"**,
because it is not signed. Before you accept, check that the name is right and that the file is in the
folder where you put it, or in `C:\Program Files\WhatFilled` ("Show more details").

A drive with 1.5 to 2 million files took between half a minute and a minute and a half. While it is read,
all parts together need up to about 950 MB of memory, and about 1 GB when it is read again to compare.

The window needs Microsoft's WebView2, which is a part of Windows 11 and of most Windows 10 PCs. If it is
missing, the window says where to get it. The command doesn't need it.

## The command
`whatfilled.exe` gives the same answers as text. Right-click an empty spot in the folder, choose "Open in
Terminal", and run `.\whatfilled C: --since 7d`. The installer puts it in `C:\Program Files\WhatFilled`, and
not on the PATH, so there run `& "C:\Program Files\WhatFilled\whatfilled.exe" C: --since 7d`. `--since` also takes hours (`24h`) or a date
(`2026-12-01`).

```
> whatfilled C: --since 7d
C: since Dec 12 15:04
14.2 GB free of 476.0 GB

ARRIVED: 48.6 GB in 3,121 files
     39.8 GB  Dec 14            C:\Users\me\Videos\holiday
      6.1 GB  Dec 15 to Dec 18  C:\Games\puzzle
      2.7 GB  Dec 12 to Dec 19  elsewhere in C:\Users\me
Arrived is not the same as "the drive grew by this much". What was deleted or replaced is
not subtracted.

MAY HAVE GROWN: 2 large files, there before and changed since
     24.0 GB  Dec 19  C:\VMs\test.vhdx
      6.4 GB  Dec 19  C:\hiberfil.sys (Windows hibernation file)
These are full sizes and last changes. How much a file grew can't be measured.
```

(A made-up example.)

## What runs as admin
The window and the command run as a normal user. Only `whatfilled-helper.exe` asks for admin, because
Windows lets nobody else read the index. It opens the drive for reading only, sends back names, sizes and
dates, and exits. Among the names are those of extra data streams, such as the mark of a download, but
never what is in them. It never sends what is in your files. Its [source](crates/helper/src/main.rs) is short
enough to read before you use it.

## Promises
- Read-only. It never changes, deletes or moves your files.
- Nothing is kept. There are no saved scans and no history. What was read is gone when the program closes.
  To compare, the window keeps a small part of the first reading: a few numbers for each file, and the
  names of files of 1 MB or more and of the folders they are in. All of it is only in memory. It is gone
  when the window closes, when you read another drive, or when the second reading fails.
- No accounts.
- No telemetry. Our code sends nothing.

Three things about the window, because of WebView2:
- It needs a folder for temporary files, and removes it when the window closes.
- WebView2 can contact Microsoft by itself. We switch that off, and then saw no connections in our
  tests, but an update of WebView2 can change that.
- If WebView2 itself crashes, Windows can send a piece of its memory to Microsoft, depending on your
  settings for diagnostic data. That piece could have file names in it.

The command doesn't use WebView2.

It is not always right. The known ways the answer can be wrong are in [LIMITS.md](LIMITS.md).

## Won't do
- Deleting or moving files
- Cleanup suggestions
- Syncing or copying
- Duplicate finding
- Saved scans
- Accounts
- Telemetry
- AI features
- Background services

## Is it right?
- **On a small test volume**, the list is exactly what Windows reported: all 82 paths and one alternate
  data stream, with the same sizes, sizes on disk, dates and number of names. To repeat that:
  `cargo test --test list`.
- **On one real drive**, with 2 million names, paths, sizes and dates were compared with Windows, except
  in 8 folders that even an admin can't open. Nothing was missing or invented. 39 files, nearly all
  open in a program, had a newer modified date in Windows than on the disk.
- **The total on that drive** was within 0.1% of WinDirStat's, once files with several names are
  counted once. WinDirStat counts every name, and showed 7% more.

Those checks were made with the command. The window and the demo use the same code for the answers. The
real drive was one drive in one computer. If it is wrong on yours, please
[say so](https://github.com/charlieramus/whatfilled/issues).

## Build it yourself
You need [Rust](https://rustup.rs). On Windows, Rust also needs the Microsoft C++ Build Tools,
which its installer offers to install. The first command downloads the Rust version that this
project uses.

```
cargo build --release
target\release\whatfilled C: --since 7d
```

The window is a workspace of its own, in `ui`. It looks for the helper in its own folder, so
`scripts\package.ps1` is the easiest way to get all three programs. How the demo is built is in
[docs/demo.md](docs/demo.md).

`cargo test` runs the tests of a workspace. `scripts\package.ps1` makes the same zip and installer as a
release, with Tauri's CLI (`cargo install tauri-cli --version 2.13.1`). The
parser is a library of its own, and also reads images of NTFS volumes. This prints everything in one:

```
cargo run -p whatfilled-ntfs --example list -- crates/ntfs/tests/fixtures/basic.ntfs.gz
```

The plan is in [PLAN.md](PLAN.md), and the current state is in [NOW.md](NOW.md).

## Licence
[MIT](LICENSE)
