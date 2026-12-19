# Limits

The known ways WhatFilled's answer can be wrong. Nothing is released yet, so these are limits
of the approach, not of a finished tool.

- **"Arrived" is not "the drive grew by this much".** If an app update replaces 5 GB with
  5 GB, then 5 GB arrived and the drive did not grow.
- **Deleted files are not shown.** Past usage can't be fully rebuilt from what is on the
  drive now.
- **Creation dates can be rewritten.** Some unzip tools and installers change them. NTFS
  keeps a second set of dates that often shows the real one, but a later rename or move can
  overwrite that too.
- **Growth can't be measured from one scan.** A file that grew, such as a virtual disk or a
  database, shows only as "may have grown", with no amount.
- **Not all used space is counted.** The space that folders and NTFS's own bookkeeping inside
  files take is left out, so the total is less than the used space that Windows shows.
- **Hard links count once.** Tools that count every name of a file show a higher total. On the
  drive we tested, WinDirStat showed 29 GB more for this reason.
- **Recent changes to open files can be missing.** The answer comes from what is written on the
  disk. For some files that a program has open, such as logs and databases, Windows writes the
  modified date there later than it shows it.
- **NTFS drives only.**
