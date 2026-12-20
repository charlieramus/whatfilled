# Limits

The known ways WhatFilled's answer can be wrong.

- **"Arrived" is not "the drive grew by this much".** If an app update replaces 5 GB with
  5 GB, then 5 GB arrived and the drive did not grow.
- **Deleted files are not shown.** Past usage can't be fully rebuilt from what is on the
  drive now.
- **Periods in the past are less complete.** What arrived then and was deleted since is missing, so old
  days look smaller than they were. The biggest day is the biggest of what is still there, and can be
  another one than it was then. "May have grown" goes by the last change only: a file that
  changed in that period and again later is not shown for it.
- **A file can look older than it is.** Windows' own unzip, `robocopy`, and moving a file from
  another drive in Explorer set its created date back. NTFS keeps a second date with the name, and
  WhatFilled uses the later of the two, so these files still show up at the right time. But if such
  a file is then renamed, or moved to another folder, the second date is overwritten. The file
  then shows its old date, and is missing from what arrived. Renaming the folder it is in does no harm.
- **Saving can keep the old date.** Many programs save a file by replacing it, or by deleting it and
  making it again. Windows then often gives the new file the created date of the old one, so it does
  not show as arrived. If it has at least 100 MB, it shows as "may have grown". Programs that write a new
  file and rename it over the old one do it the other way round: the whole file shows as arrived.
- **Growth can't be measured from one scan.** A file that grew, such as a virtual disk or a
  database, shows only as "may have grown", with no amount. Files under 100 MB are not shown.
- **Not all used space is counted.** The space that folders and NTFS's own bookkeeping inside
  files take is left out, so the total is less than the used space that Windows shows.
- **How full the drive is comes from Windows,** at the moment when the drive was read. It doesn't change while
  the window is open. If an administrator limits how much each user may store, Windows can give that limit
  as the size of the drive.
- **Hard links count once.** Tools that count every name of a file show a higher total. On the
  drive we tested, WinDirStat showed 29 GB more for this reason. Such a file is in the lists and on the
  map only under its first name. Its details have all of them.
- **Recent changes to open files can be missing.** The answer comes from what is written on the
  disk. For some files that a program has open, such as logs and databases, Windows writes the
  modified date there later than it shows it.
- **The window may contact Microsoft.** Our code makes no connections, and what was read from the drive
  stays in the program. But the window shows its page with WebView2, a part of Windows, which by itself
  asks Microsoft for settings and updates, and sometimes `substrate.office.com`, probably for the
  profile of the Windows account. We switch that off, and then found no connections in our tests. The
  switches are mostly undocumented, so an update of WebView2 can bring them back. The command
  `whatfilled.exe` doesn't use WebView2.
- **A crash can leave something behind.** WebView2 needs a folder for temporary files, which is removed when
  the window closes. If the window is ended by force, the folder stays until the next window starts. We
  searched it for names from the drive and found none. But if WebView2's own part crashes, it saves a piece
  of its memory there, which could have names in it. Depending on your Windows settings for diagnostic data,
  that can also be sent to Microsoft.
- **Windows can keep what you copy.** If the clipboard history of Windows is on, the text from "Copy as
  text" stays in it, and Windows can also sync it to your other devices. That is a setting of Windows,
  under System and then Clipboard, and WhatFilled doesn't change it.
- **Wrong clocks.** Files with a date in the future are counted in no period. The answer says how many
  there are.
- **Labels go by the place only.** For about 30 well-known places, the answer says what they are, such as
  "Windows hibernation file". It goes by the path alone and never looks into a file, so on an unusual
  setup a label can be wrong. It also covers everything in such a folder, whoever put it there. Most
  things have no label, and that says nothing about them.
- **Kinds go by the ending of the name only.** "Videos" or "Programs and games" comes from an ending such as
  `.mp4`, and nothing looks into the file. A file with another ending than it should have is counted as the
  wrong kind, and a part of a game can count as sound or as a picture. Endings that are used for many things,
  such as `.bin` and `.dat`, are in "Other", and so are large files of Windows, such as the hibernation file.
  "Other" says only that the name doesn't tell. On the one drive we measured, it was about a quarter.
- **NTFS drives only.**
