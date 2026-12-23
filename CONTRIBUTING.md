# Contributing

**The most useful thing is to try WhatFilled on your own drive** and to
[say what was wrong or confusing](https://github.com/charlieramus/whatfilled/issues/new/choose). It has been
tried on very few computers so far.

For code, please open an issue before you write more than a small fix. WhatFilled stays small on purpose:
a new feature has to help answer "what filled this drive, and when?", and the
[Won't do](README.md#wont-do) list is meant seriously.

- How to build it is in the [README](README.md#build-it-yourself), and the demo is in
  [docs/demo.md](docs/demo.md).
- Before a pull request, run `cargo fmt --check`, `cargo clippy --all-targets` and `cargo test`, here and in
  `ui`. CI runs them too.
- The parser must never panic, whatever it reads. A bug in it needs a test that shows it.
- **Never add anything from a real drive,** also not in a test or a picture: no images, names or paths.
  Test disks are made up.
- If an answer can be wrong in a new way, it belongs in [LIMITS.md](LIMITS.md).
