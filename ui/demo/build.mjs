// Builds the demo into ui/target/demo:
//
//     node ui/demo/build.mjs
//
// Needs the wasm-bindgen program, in the same version as in ui/demo/Cargo.toml:
//
//     cargo install wasm-bindgen-cli --version 0.2.130 --locked

import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

process.chdir(fileURLToPath(new URL("..", import.meta.url)));
const out = "target/demo";
const run = (program, ...args) => execFileSync(program, args, { stdio: "inherit" });

const wanted = /^wasm-bindgen = "=(.+)"$/m.exec(readFileSync("demo/Cargo.toml", "utf8"))[1];
const found = execFileSync("wasm-bindgen", ["--version"], { encoding: "utf8" }).trim();
if (found !== `wasm-bindgen ${wanted}`) {
  throw new Error(`This needs wasm-bindgen ${wanted}, but there is ${found}.`);
}

const target = "wasm32-unknown-unknown";
run("cargo", "build", "--locked", "--profile", "demo", "--target", target, "-p", "whatfilled-demo");
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
run("wasm-bindgen", "--target", "web", "--no-typescript", "--out-dir", out, `target/${target}/demo/whatfilled_demo.wasm`);
// The page is the same as in the window. The demo has its own start.js, and says
// around the page what it is.
for (const name of readdirSync("page")) copyFileSync(`page/${name}`, `${out}/${name}`);
for (const name of ["start.js", "demo.css", "still-light.webp", "still-dark.webp"]) {
  copyFileSync(`demo/${name}`, `${out}/${name}`);
}
let html = readFileSync("page/index.html", "utf8");
for (const [before, file, after] of [
  // Before the script, which its rules are for.
  ["", "head.html", "<title>"],
  ["<body>", "top.html", ""],
  ["</header>", "fallback.html", ""],
]) {
  if (html.split(before + after).length !== 2) throw new Error(`index.html needs one ${before}${after}`);
  const text = readFileSync(`demo/${file}`, "utf8");
  html = html.replace(before + after, () => `${before}\n${text}${after}`);
}
writeFileSync(`${out}/index.html`, html);

for (const name of ["whatfilled_demo_bg.wasm", "whatfilled_demo.js"]) {
  const zipped = gzipSync(readFileSync(`${out}/${name}`)).length;
  console.log(`${name}: ${statSync(`${out}/${name}`).size} bytes, ${zipped} as a download`);
}
