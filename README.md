# WhatFilled

WhatFilled will show what arrived on a Windows drive and when, on the first run, with no
earlier scan. It will do this by reading the index of files that NTFS already keeps.

**Nothing is released yet.** There is no app to download. What works is the parser: a library
that lists the files in an image of an NTFS volume. It does not read a live drive yet.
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
cargo run --example list -- crates/ntfs/tests/fixtures/basic.ntfs.gz
```

The first command compares the parser's list with what Windows reported about the same test
volume. The second prints that list.

## Licence
[MIT](LICENSE)
