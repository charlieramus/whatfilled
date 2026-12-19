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

## Is it right?
On our test volume, the parser's list is exactly what Windows reported: all 82 paths and one
alternate data stream, with the same sizes, sizes on disk, dates and number of names. Nothing is
missing and nothing is invented. To repeat that comparison:

```
cargo test --test list
```

This is one small volume of made-up files. The parser has not been tried on a real drive yet.

## Try it
You need [Rust](https://rustup.rs). On Windows, Rust also needs the Microsoft C++ Build Tools,
which its installer offers to install. The first command downloads the Rust version that this
project uses.

```
cargo test
cargo run --example list -- crates/ntfs/tests/fixtures/basic.ntfs.gz
```

The first runs all tests. The second prints the list, one line for each path:
- `created` is the date that Windows shows. `first_created` is the second date that NTFS keeps.
- `on_disk` is 0 for folders, and for files small enough to fit in the index itself.
- Names that start with `$` are NTFS's own files, which Windows hides.

## Licence
[MIT](LICENSE)
