# Security

One part of WhatFilled, `whatfilled-helper.exe`, runs as admin, and the parser reads data that could be
damaged or made to cause harm. So reports about either are very welcome.

**Please report a problem in private,** with
[Report a vulnerability](https://github.com/charlieramus/whatfilled/security/advisories/new), and not as a
public issue. Say which version you used and how to repeat it. Don't send an image of a real drive: it has
the names of all your files in it, and pieces of what is in them.

WhatFilled is made by one person in their free time, so there is no promised time for an answer.

Only the [latest release](https://github.com/charlieramus/whatfilled/releases/latest) gets fixes.

## What counts
- Another program can use the helper, or its pipe, to get admin rights or the list of files.
- A disk image or a drive makes the parser crash, hang, or use memory without a limit.
- WhatFilled changes something on the drive that it reads, or sends or keeps names from it. What WebView2
  can do by itself is in [LIMITS.md](LIMITS.md).
- A release, or how it is built, can be tampered with.

That Windows warns about an "Unknown publisher" is known: the programs are not signed yet.
