# Dependencies

Every dependency that we chose has a row here that says why it is needed. What those bring in
themselves is in the `Cargo.lock` files.

## Parser (`crates/ntfs`)

| Dependency | Kind | Why |
|---|---|---|
| *(none)* | runtime | The parser has no runtime dependencies, on purpose |
| `flate2` | dev | Unpacks the compressed test volumes, for the tests and the `list` example. Never part of the tool |
| `whatfilled-made-up` | dev | Our own: volumes that are built by hand |

Check the runtime list with `cargo tree -p whatfilled-ntfs -e normal`.

## Helper (`crates/helper`)

| Dependency | Kind | Why |
|---|---|---|
| `windows-sys` | runtime | Microsoft's own list of Windows calls, without code of its own. For what Rust's standard library lacks: the admin prompt, the pipe, local time, and a look at what kind of drive it is |

Only the library uses it, for the program that asks. The helper program itself, which runs as
admin, uses the standard library and our parser.

## The answers (`crates/arrivals`)

| Dependency | Kind | Why |
|---|---|---|
| *(none but our parser)* | runtime | It only counts and compares |
| `whatfilled-made-up` | dev | Our own: volumes that are built by hand, read twice for the comparison |

## What the page draws (`crates/view`)

| Dependency | Kind | Why |
|---|---|---|
| *(none but our own crates)* | runtime | Dividing a rectangle into blocks is a page of arithmetic |

## The command (`crates/cli`)

| Dependency | Kind | Why |
|---|---|---|
| *(none but our own crates)* | runtime | Arguments are read by hand, and the report is plain text |

## Made-up volumes (`crates/made-up`)

| Dependency | Kind | Why |
|---|---|---|
| *(none)* | runtime | It only puts bytes together. Used by the tests and the demo, and never part of the tool |

## The page's questions (`ui/bridge`)

| Dependency | Kind | Why |
|---|---|---|
| `serde`, `serde_json` | runtime | Read the page's questions and write the answers, as JSON. Text from the drive has to be escaped correctly, which is easy to get wrong by hand |

## The demo (`ui/demo`)

| Dependency | Kind | Why |
|---|---|---|
| `wasm-bindgen` | runtime | Passes text between JavaScript and WebAssembly |
| `serde_json` | dev | Reads the questions of the test |
| `wasm-bindgen-cli` (a tool, not linked in) | build | Makes the JavaScript side of that. It has to be the same version |

## The window (`ui/app`)

`ui/` is a separate workspace with its own `Cargo.lock` and `deny.toml`, so nothing here can get into the
command, the parser, or the helper that runs as admin. CI checks its licences and advisories too.

| Dependency | Kind | Why |
|---|---|---|
| `tauri` | runtime | Opens a window with our page in it, through the WebView2 that Windows has. Only the features `wry` (the window) and `custom-protocol` (the page is inside the program) are on |
| `serde` | runtime | Turns our answers into JSON for the page. Tauri needs it anyway |
| `whatfilled-helper` | runtime | Our own: starts the helper, gets the list, and selects a file in Explorer |
| `whatfilled-bridge`, `whatfilled-ntfs` | runtime | Our own: answers the page's questions, and the type of the list |
| `tauri-build` | build | Puts the icon, the page and the list of allowed commands into the program |

**What comes along:** about 200 crates from others for the program, where the command has 2. About
120 of them are code in the program, and the rest only run while it is built. See them with
`cargo tree -e normal` in `ui/`. Five names come in two versions, listed in `ui/deny.toml`.

**Licences other than MIT:** Apache-2.0, Unicode-3.0, Zlib and MPL-2.0. Five crates have MPL-2.0:
`cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext` and `selectors`. Whoever ships a program
with them has to say how to get the source of those files, and has to publish changes to them. We change nothing, so
the release has to include the licence and a link to the source of each, at the version that we use.
Only `option-ext` ends up in the program. The other four run while it is built.

`scripts/package.ps1` puts the licence of every crate in the program into the zip, each with a link to
its source. Two crates come without a text, so theirs are in `scripts/licences`. One of them,
`webview2-com-sys`, contains Microsoft's `WebView2LoaderStatic.lib`, which has a licence of its own.

## Fuzzing (`crates/ntfs/fuzz`)

A separate package with its own `Cargo.lock`, so the parser's own build never sees these. The
licence and advisory check in CI does not cover it.

| Dependency | Why |
|---|---|
| `whatfilled-made-up` | Our own: volumes that are built by hand |
| `libfuzzer-sys` | Makes the damaged inputs and watches for crashes |
| `flate2` | Unpacks the test volume that the inputs start from |
| `cargo-fuzz` (a tool, not linked in) | Builds and runs the targets |

## Build checks (CI only, not part of the tool)

| Action | Why |
|---|---|
| `actions/checkout` | Gets the code onto the CI machine |
| `EmbarkStudios/cargo-deny-action` | Checks dependency licences and security advisories |
| `actions/upload-artifact`, `actions/download-artifact` | Keep the input that made the fuzzer fail, and hand a release from one job to the next |
| `actions/upload-pages-artifact`, `actions/deploy-pages` | Put the demo on GitHub Pages. They only run on `main`, and only after Charlie has switched it on |
| `actions/attest` | Signs a statement that this repo's workflow built the zip |
