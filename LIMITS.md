# Limits

The known ways WhatFilled's answer can be wrong.

- **"Arrived" is not "the drive grew by this much".** If an app update replaces 5 GB with
  5 GB, then 5 GB arrived and the drive did not grow.
- **Deleted files are not shown.** Past usage can't be fully rebuilt from what is on the
  drive now. Only between two readings in the same window, what was deleted shows as "gone".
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
  database, shows only as "may have grown", with no amount. Files under 100 MB are not shown. "Read
  again" measures it, but only from the first reading on, and only while the window stays open.
- **A comparison sees two moments only.** A file that came and went between two readings is in neither.
  A file that grew and shrank back looks the same. Only the space on the disk counts, so new contents of
  the same size are no change.
- **Changes during a reading** may be in it or not. A reading takes about half a minute, and Windows writes
  some changes to the disk later than it shows them. So a reading again right away still finds a few
  small changes, also when nobody does anything: on the drive we tested, 11 MB in a few minutes.
- **Saving by replacing is gone and new.** A program that saves a file by deleting it and making it again,
  or by writing a new file and renaming it over the old one, makes another file for NTFS. A comparison
  shows it as gone and new, even with the same name and size. Renaming or moving a file is no change.
- **Small files that are gone have no name.** Only files that took 1 MB or more on the disk are kept with
  their name and path, to save memory. All others that are gone are counted by folder only. If that folder
  is gone too, they count for the nearest one that is still there. A file with several names is shown with
  one of them.
- **"Gone" doesn't say why.** You, a program or Windows may have deleted the file.
- **Only the same drive is compared.** Windows' serial number of the drive must be the same both times,
  so that a USB stick swapped for another one is never compared with it. If the serial number changed,
  for example because the drive was formatted, the second reading is a first one.
- **Files and free space don't match exactly.** A comparison counts files, and the free space also changes
  with what is not counted (see below). The page shows both, and never the difference between them. On the
  drive we tested, they agreed within 1 MB after 2.5 GB of changes, but in a few quiet minutes the free
  space shrank by 4 MB where the files grew by about 10 MB.
- **Not all used space is counted.** The space that folders and NTFS's own bookkeeping inside
  files take is left out, so the total is less than the used space that Windows shows.
- **How full the drive is comes from Windows,** at the moment when the drive was read. It doesn't change while
  the window is open, until the drive is read again. If an administrator limits how much each user may store, Windows can give that limit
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
- **The installer asks for admin once, and writes outside its folder.** It installs for all users, in
  `C:\Program Files\WhatFilled`, so that no other program of yours can swap `whatfilled-helper.exe`, which
  runs as admin. Besides that folder, it writes a Start menu entry, an entry in the list of installed
  programs, and one registry key with the folder, all of them removed again on uninstall. On the PC we
  tried, nothing of it was left after uninstalling. Its uninstaller offers "Delete the application data":
  WhatFilled has none, so that box changes nothing. Nothing about a drive is ever written by it. The zip
  writes nothing but what you extract.
- **Windows can keep what you copy.** If the clipboard history of Windows is on, the text from "Copy as
  text" stays in it, and Windows can also sync it to your other devices. That is a setting of Windows,
  under System and then Clipboard, and WhatFilled doesn't change it.
- **Wrong clocks.** Files with a date in the future are counted in no period. The answer says how many
  there are.
- **"Not changed" is not "not needed" or "not used".** "Age" counts from the later of two dates: when a file
  arrived and when it was last changed. Neither says when it was last opened, and WhatFilled doesn't show
  that, because Windows' dates for it can't be trusted. Photos, and most files of Windows, are
  never changed and still needed.
- **Age is only as right as the dates.** Programs can set them to anything. An update, a sync or a backup can
  touch a file without anyone using it, so it looks new. A file whose dates were set back, and that was then
  renamed or moved, looks older than it is. If a date is missing or in the future, the age is "unknown", and never
  new. The steps are 30, 183, 365 and 730 days, and not calendar months.
- **"Marked as downloaded" is at least that much.** Browsers and Windows put a mark on files from the internet,
  the data stream `Zone.Identifier`, and "Downloaded" shows the files that have it. Many programs set none,
  such as game launchers, and what an installer writes usually has none either. The mark can be
  removed, for example with "Unblock", and it is lost on a drive that doesn't use NTFS, such as most USB
  sticks. So a file without it can be from the internet too.
- **The mark doesn't say where a file is from.** It can also be from a local network, and files that were
  unzipped can get it from the archive. In the mark can be the address of the download. That is private, so
  WhatFilled never looks at it, and only at whether the mark is there.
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
