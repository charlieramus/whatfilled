# The demo

https://charlieramus.github.io/whatfilled/ shows WhatFilled in a browser: the same parser, the same answers and the same page as the window, on a disk that is made up (`crates/made-up`). All of it runs in the browser. The page loads nothing from other sites and sends nothing. GitHub serves the files, and sees who asks for them, as with any page there.

## In another page

```html
<iframe src="https://charlieramus.github.io/whatfilled/" title="WhatFilled, live demo" width="100%" height="1150" loading="lazy" sandbox="allow-scripts allow-popups allow-popups-to-escape-sandbox" style="border: 0"></iframe>
```

With `sandbox`, the demo can't touch the page around it. It follows light and dark mode, and fits into 320 pixels. The lists are below the map, so the frame can be scrolled.

## Building it

```
cargo install wasm-bindgen-cli --version 0.2.130 --locked
node ui/demo/build.mjs
```

The result is in `ui/target/demo`. It needs a web server, because browsers don't load WebAssembly from a file: `python -m http.server -d ui/target/demo`.

`still-light.webp` and `still-dark.webp` are pictures of the demo, for browsers where it can't run. They have to be made again by hand if the look changes.

## Publishing it

`.github/workflows/pages.yml` publishes every push to `main` that passes CI, while the repository variable `PUBLISH_DEMO` is `true`.
