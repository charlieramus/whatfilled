# Fuzzing

A fuzzer runs the parser on millions of damaged inputs and looks for a crash, a hang or too much
memory. There are three targets, in `crates/ntfs/fuzz/fuzz_targets`:

| Target | Input | Also checked |
|---|---|---|
| `record` | One file record | The number of attributes fits in the record |
| `runs` | A run list | Every run has a length, and there are no more than fit in the input |
| `volume` | A small volume | No more records than the image has room for, and no endless paths |

Each input may take at most 10 seconds and 1 GB of memory.

CI runs every target for a minute on each push, and for half an hour every week
(`.github/workflows/fuzz.yml`).

## Running it

```
rustup toolchain install nightly-2026-12-15 --profile minimal
cargo install cargo-fuzz --version 0.13.2 --locked
cd crates/ntfs
cargo run --manifest-path fuzz/Cargo.toml --bin seeds
cargo +nightly-2026-12-15 fuzz run volume -- -max_len=90000 -timeout=10 -rss_limit_mb=1024 -max_total_time=60
```

The `seeds` step writes the inputs to start from: every record and run list of the test volume,
and two small volumes.

**On Windows**, the Visual C++ tools folder that has `clang_rt.asan_dynamic-x86_64.dll` must be in
`PATH`. A failed check is reported there, but the input is not saved. Run it on Linux to get the
input, or take it from the failed CI run.

## When it finds something

Find the cause, and build the smallest input that shows it as a test in
`crates/ntfs/tests/hostile.rs`, or `memory.rs` if it is about memory. Do not commit the input.
