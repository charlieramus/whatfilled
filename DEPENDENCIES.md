# Dependencies

Every dependency that we chose has a row here that says why it is needed. What those bring in
themselves is in the `Cargo.lock` files.

## Parser (`crates/ntfs`)

| Dependency | Kind | Why |
|---|---|---|
| *(none)* | runtime | The parser has no runtime dependencies, on purpose |
| `flate2` | dev | Unpacks the compressed test volumes, for the tests and the `list` example. Never part of the tool |

Check the runtime list with `cargo tree -p whatfilled-ntfs -e normal`.

## Helper (`crates/helper`)

| Dependency | Kind | Why |
|---|---|---|
| `windows-sys` | runtime | Microsoft's own list of Windows calls, without code of its own. For what Rust's standard library lacks: the admin prompt, the pipe, local time, and a look at what kind of drive it is |

Only the library uses it, for the program that asks. The helper program itself, which runs as
admin, uses the standard library and our parser.

## The two answers (`crates/arrivals`)

| Dependency | Kind | Why |
|---|---|---|
| *(none but our parser)* | runtime | It only counts and compares |

## The command (`crates/cli`)

| Dependency | Kind | Why |
|---|---|---|
| *(none but our own crates)* | runtime | Arguments are read by hand, and the report is plain text |

## Fuzzing (`crates/ntfs/fuzz`)

A separate package with its own `Cargo.lock`, so the parser's own build never sees these. The
licence and advisory check in CI does not cover it.

| Dependency | Why |
|---|---|
| `libfuzzer-sys` | Makes the damaged inputs and watches for crashes |
| `flate2` | Unpacks the test volume that the inputs start from |
| `cargo-fuzz` (a tool, not linked in) | Builds and runs the targets |

## Build checks (CI only, not part of the tool)

| Action | Why |
|---|---|
| `actions/checkout` | Gets the code onto the CI machine |
| `EmbarkStudios/cargo-deny-action` | Checks dependency licences and security advisories |
| `actions/upload-artifact`, `actions/download-artifact` | Keep the input that made the fuzzer fail, and hand a release from one job to the next |
| `actions/attest` | Signs a statement that this repo's workflow built the zip |
