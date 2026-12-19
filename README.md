# WhatFilled

WhatFilled will show what arrived on a Windows drive and when, on the first run, with no
earlier scan. It will do this by reading the index of files that NTFS already keeps.

**Nothing is released yet.** There is no app to download, and the NTFS parser is not written.
The plan is in [PLAN.md](PLAN.md), and the current state is in [NOW.md](NOW.md).

## Promises
- Read-only. It will never change the drive it looks at.
- No deleting or moving files.
- No accounts.
- No telemetry.

It will not always be right. The known ways the answer can be wrong are in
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

## Checks
With [Rust](https://rustup.rs) installed:

```
cargo test
```

## Licence
[MIT](LICENSE)
