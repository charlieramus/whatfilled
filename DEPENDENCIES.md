# Dependencies

Every dependency has a row here that says why it is needed.

## Parser (`crates/ntfs`)

| Dependency | Kind | Why |
|---|---|---|
| *(none)* | runtime | The parser has no runtime dependencies, on purpose |
| `flate2` | dev | Unpacks the compressed test volumes. Never part of the tool |

Check the runtime list with `cargo tree -p whatfilled-ntfs -e normal`.

## Fuzzing (`crates/ntfs/fuzz`)

A separate package with its own `Cargo.lock`, so the parser's own build never sees these.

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
| `actions/upload-artifact` | Keeps the input that made the fuzzer fail |
