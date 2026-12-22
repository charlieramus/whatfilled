// Opens the demo in real browsers, as GitHub Pages serves it: in a folder with the repo's name.
// Build it first, with build.mjs. Needs a WebDriver program, such as geckodriver or chromedriver:
//
//     DRIVERS="path/to/geckodriver path/to/chromedriver" node --test ui/demo/tests/browser.test.mjs
//
// FIREFOX is the path of Firefox, if geckodriver doesn't find it.

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { extname } from "node:path";
import { after, before, test } from "node:test";

const TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css",
  ".svg": "image/svg+xml",
  ".wasm": "application/wasm",
  ".webp": "image/webp",
};
const DEMO = "/whatfilled/";
// As in docs/demo.md.
const FRAME = /<iframe[^>]*>/.exec(readFileSync(new URL("../../../docs/demo.md", import.meta.url)))[0];

/** Every path that was asked for. */
let asked = [];
/** As if the browser could not run the WebAssembly. */
let isBroken = false;
const server = createServer((request, response) => {
  const { pathname, searchParams } = new URL(request.url, "http://localhost");
  asked.push(pathname);
  if (pathname === "/embed") {
    const frame = FRAME.replace(/src="[^"]*"/, `src="${DEMO}"`);
    return response.writeHead(200, { "content-type": TYPES[".html"] }).end(`${frame}</iframe>`);
  }
  const name = pathname === DEMO ? "index.html" : pathname.slice(DEMO.length);
  try {
    if (!pathname.startsWith(DEMO) || name.includes("..")) throw new Error("not in the demo");
    let body = readFileSync(new URL(`../../target/demo/${name}`, import.meta.url));
    if (isBroken && name === "whatfilled_demo.js") body = "export default () => { throw new Error() }";
    if (searchParams.has("noscript")) body = String(body).replace(/<script.*<\/script>/g, "");
    // GitHub Pages sends this too.
    const headers = { "content-type": TYPES[extname(name)], "access-control-allow-origin": "*" };
    response.writeHead(200, { ...headers, "cache-control": "no-store" }).end(body);
  } catch {
    response.writeHead(404).end();
  }
});
before(() => new Promise((done) => server.listen(0, "127.0.0.1", done)));
after(() => server.close());

const sleep = (time) => new Promise((done) => setTimeout(done, time));

async function browser(path) {
  const port = 20_000 + Math.floor(Math.random() * 20_000);
  const driver = spawn(path, [`--port=${port}`], { stdio: "ignore" });
  const call = async (method, url, body) => {
    const headers = { "content-type": "application/json" };
    const options = { method, headers, body: body && JSON.stringify(body) };
    const answer = await fetch(`http://127.0.0.1:${port}${url}`, options);
    const { value } = await answer.json();
    if (!answer.ok) throw new Error(`${url}: ${value.message}`);
    return value;
  };
  for (let tries = 0; tries < 50; tries += 1) {
    if (await call("GET", "/status").catch(() => null)) break;
    await sleep(100);
  }
  const firefox = { args: ["-headless"], ...(process.env.FIREFOX && { binary: process.env.FIREFOX }) };
  const isFirefox = /gecko/.test(path);
  const options = isFirefox
    ? { "moz:firefoxOptions": firefox }
    : { "goog:chromeOptions": { args: ["--headless=new"] } };
  const wanted = { capabilities: { alwaysMatch: options } };
  const made = await call("POST", "/session", wanted).catch((error) => {
    driver.kill();
    throw error;
  });
  const session = `/session/${made.sessionId}`;
  const run = (script) => call("POST", `${session}/execute/sync`, { script, args: [] });
  return {
    name: `${made.capabilities.browserName} ${made.capabilities.browserVersion}`,
    run,
    open: (path) => {
      const url = `http://127.0.0.1:${server.address().port}${path}`;
      return call("POST", `${session}/url`, { url });
    },
    frame: () => call("POST", `${session}/frame`, { id: 0 }),
    /** With the mouse, so that the browser knows that it was the user. */
    click: async (css) => {
      const found = await call("POST", `${session}/element`, { using: "css selector", value: css });
      await call("POST", `${session}/element/${Object.values(found)[0]}/click`, {});
    },
    press: (key) => {
      const value = { Escape: "\uE00C", Enter: "\uE007", ArrowLeft: "\uE012", ArrowRight: "\uE014", Home: "\uE011", End: "\uE010" }[key];
      const actions = ["keyDown", "keyUp"].map((type) => ({ type, value }));
      return call("POST", `${session}/actions`, { actions: [{ type: "key", id: "keys", actions }] });
    },
    wait: async (condition) => {
      for (let tries = 0; tries < 100; tries += 1) {
        if (await run(`return Boolean(${condition})`)) return;
        await sleep(100);
      }
      const text = await run("return document.body.innerText");
      assert.fail(`${condition} did not happen. The page says:\n${text}`);
    },
    close: async () => {
      await call("DELETE", session).catch(() => {});
      driver.kill();
    },
  };
}

const READY = `document.querySelector("#grown li")`;

for (const driver of (process.env.DRIVERS ?? "").split(" ").filter(Boolean)) {
  test(driver, async (t) => {
    const page = await browser(driver);
    t.diagnostic(page.name);
    try {
      await t.test("shows the two answers", async () => {
        asked = [];
        await page.open(DEMO);
        await page.wait(READY);
        const text = await page.run("return document.body.innerText");
        assert.match(text, /This disk is made up/);
        assert.match(text, /\d+\.\d GB arrived in the last 7 days/);
        assert.match(text, /In \d+ files on C:, which has \d+\.\d GB free of 500\.0 GB\./);
        assert.match(text, /C:\\Games\\Tidewick Hollow/);
        assert.match(text, /C:\\VMs\\workshop\.vhdx/);
        // What well-known places are, in both lists.
        assert.match(text, /SoftwareDistribution\\Download\s+Windows Update files/);
        assert.match(text, /hiberfil\.sys\s+Windows hibernation file/);
        assert.equal(await page.run(`return document.getElementById("fallback").hidden`), true);
        assert.equal(await page.run(`return document.getElementById("error").hidden`), true);
        const loaded = await page.run(
          `return performance.getEntriesByType("resource").map((entry) => new URL(entry.name).origin)
            .filter((origin) => origin !== location.origin)`,
        );
        assert.deepEqual(loaded, []);
        // Nothing next to its own folder.
        const outside = asked.filter((path) => !path.startsWith(DEMO) && path !== "/favicon.ico");
        assert.deepEqual(outside, []);
      });

      await t.test("what kind of files arrived", async () => {
        const kinds = () => page.run(`return [...document.querySelectorAll("#kinds li")].map((row) =>
          [row.querySelector("b").textContent, row.querySelector("span").textContent])`);
        const week = await kinds();
        assert.deepEqual(week[0][1], "Programs and games");
        assert.deepEqual(week.at(-1)[1], "Other");
        assert.ok(week.some(([size, kind]) => kind === "Videos" && / GB$/.test(size)));
        // The bars are shares of the total, so together they are as long as one whole bar.
        const bars = await page.run(`return [...document.querySelectorAll("#kinds i")].map((bar) =>
          parseFloat(getComputedStyle(bar).getPropertyValue("--share").replace("max(2px,", "")))`);
        assert.ok(Math.abs(bars.reduce((sum, share) => sum + share, 0) - 100) < 0.01, `${bars}`);
      });

      await t.test("a click lights one kind, and nothing else changes", async () => {
        const text = (css) => page.run(`return document.querySelector(${JSON.stringify(css)})?.textContent`);
        const rest = () => page.run(`return ["answer", "files", "biggest", "also", "arrived-total", "arrived", "grown"]
          .map((id) => document.getElementById(id).textContent)`);
        const marks = () => page.run(`return document.querySelectorAll(".block.grown").length`);
        const heights = () => page.run(`return [...document.querySelectorAll(".part")].map((part) => part.style.height)`);
        const [before, all, grown] = [await rest(), await heights(), await marks()];
        const videos = `#kinds [value="Videos"]`;
        const size = await text(`${videos} b`);
        assert.equal(await text("#lit"), "Arrived");
        await page.click(videos);
        await page.wait(`document.getElementById("lit").textContent.startsWith("Only")`);
        assert.equal(await text("#lit"), `Only videos that arrived are lit: ${size} on C:`);
        assert.equal(await text("#spoken"), "Only videos that arrived are lit on the map.");
        assert.equal(await page.run(`return document.getElementById("shown").className`), "only");
        assert.deepEqual([await rest(), await marks()], [before, grown]);
        assert.notDeepEqual(await heights(), all);
        const pressed = () => page.run(`return [...document.querySelectorAll("#kinds [aria-pressed=true]")].map((row) => row.value)`);
        assert.deepEqual(await pressed(), ["Videos"]);
        assert.equal(await page.run("return document.activeElement.value"), "Videos");
        // All that the map says about one kind is said as such.
        assert.doesNotMatch(await text("#blocks"), /arrived/);
        assert.match(await text("#blocks"), / GB lit/);
        const top = await page.run(`return document.getElementById("lit").getBoundingClientRect().top`);
        assert.ok(top >= 0, `the line above the map is at ${top}`);
        // It stays with another period, and when there is nothing of it.
        await page.click("#lengths [value='24']");
        await page.wait(`document.getElementById("lit").textContent.startsWith("Nothing")`);
        assert.equal(await text("#lit"), "Nothing is lit, because no videos arrived in the last 24 hours");
        await page.wait(`document.getElementById("spoken").textContent.endsWith(" Nothing is lit, because no videos arrived in the last 24 hours")`);
        await page.click("#lengths [value='168']");
        await page.wait(`document.querySelector('${videos}[aria-pressed=true]')`);
        // A folder says both: all that arrived in it, and how much of that is lit.
        await page.click("#arrived li button");
        await page.wait(`/arrived/.test(document.getElementById("arrived-in")?.textContent)`);
        assert.match(await text("#arrived-in"), /^\d+\.\d GB arrived in the last 7 days, none of it videos\.$/);
        await page.click(`#kinds [value="Programs and games"]`);
        await page.wait(`/ all of it programs and games\\.$/.test(document.getElementById("arrived-in").textContent)`);
        await page.click(videos);
        await page.wait(`/videos/.test(document.getElementById("arrived-in").textContent)`);
        await page.run(`document.querySelector(".block:not(.folder)").click()`);
        await page.wait(`/not lit/.test(document.getElementById("arrived-in")?.textContent)`);
        assert.match(await text("#arrived-in"), /arrived in the last 7 days\. It is not lit, because only videos are\.$/);
        await page.click("#trail button");
        await page.wait(`document.querySelectorAll("#trail li").length === 1`);
        // The button above the map shows everything again, and so does a second click on the row.
        await page.click("#all");
        await page.wait(`document.getElementById("lit").textContent === "Arrived"`);
        assert.equal(await page.run("return document.activeElement.id"), "map");
        assert.deepEqual([await pressed(), await heights()], [[], all]);
        assert.equal(await page.run(`return document.getElementById("shown").className`), "");
        await page.click(videos);
        await page.wait(`document.getElementById("lit").textContent.startsWith("Only")`);
        await page.click(videos);
        await page.wait(`document.getElementById("lit").textContent === "Arrived"`);
        assert.deepEqual([await pressed(), await heights(), await rest()], [[], all, before]);
        assert.equal(await page.run(`return document.getElementById("all").hidden`), true);
      });

      await t.test("the slider and the map work", async () => {
        const answer = await page.run(`return document.getElementById("answer").textContent`);
        await page.run(`const from = document.getElementById("from"); from.value = 10;
          from.dispatchEvent(new Event("input", { bubbles: true }))`);
        await page.wait(`document.getElementById("answer").textContent !== ${JSON.stringify(answer)}`);
        // A click on a folder goes into it, and one on a file only chooses it.
        await page.run(`document.querySelector(".block.open").click()`);
        await page.wait(`document.querySelector("#trail button")`);
        const folder = await page.run(`return document.querySelector("#trail [aria-current]").textContent`);
        await page.wait(`document.querySelector("#details .title")?.textContent.endsWith(${JSON.stringify(folder)})`);
        await page.run(`document.querySelector(".block:not(.folder)").click()`);
        await page.wait(`!document.getElementById("mark").hidden`);
        // C:, and the two folders of the chain that was clicked.
        assert.equal(await page.run(`return document.querySelectorAll("#trail li").length`), 3);
      });

      await t.test("a chain of folders is one block, by mouse and by keyboard", async () => {
        await page.open(DEMO);
        await page.wait(READY);
        const text = (css) => page.run(`return document.querySelector(${JSON.stringify(css)})?.textContent`);
        const steps = (many) => page.wait(`document.querySelectorAll("#trail li").length === ${many}`);
        const told = (title) => page.wait(`document.querySelector("#details .title")?.textContent === ${JSON.stringify(title)}`);
        const names = await page.run(`return [...document.querySelectorAll(".open > .name")].map((name) => name.firstChild.data)`);
        assert.ok(names.includes("Users › alex"), names.join("\n"));
        assert.ok(!names.includes("Users") && !names.includes("alex"));
        // The mouse: a click goes to the last folder, and the trail has all of them.
        const chain = `[...document.querySelectorAll(".block.open")].find((block) =>
          block.querySelector(".name")?.firstChild.data === "Users › alex")`;
        await page.run(`${chain}.click()`);
        await told("C:\\Users\\alex");
        assert.equal(await text("#trail"), "C:Usersalex");
        // The one in the middle can still be opened, and leads back.
        await page.click("#trail li:nth-child(2) button");
        await told("C:\\Users");
        await page.wait(`document.querySelectorAll("#blocks > .block").length > 10`);
        // The keyboard: Escape doesn't stop in the middle.
        await page.press("Escape");
        await steps(1);
        await page.press("ArrowRight");
        await told("C:\\Users\\alex");
        assert.equal(await page.run(`return document.getElementById("mark").hidden`), false);
        assert.equal(await page.run("return document.activeElement.id"), "map");
        // Enter goes to the first block inside, and Escape back to the chain.
        await page.press("Enter");
        await told("C:\\Users\\alex\\Videos");
        await page.press("Escape");
        await told("C:\\Users\\alex");
        await page.click("#details button");
        await steps(3);
        await page.press("Escape");
        await steps(1);
        // A row of a list that leads to the end of one: SoftwareDistribution has only this folder.
        const rows = `[...document.querySelectorAll("#arrived li button")]`;
        const download = "C:\\Windows\\SoftwareDistribution\\Download";
        await page.run(`${rows}.find((row) => row.textContent === ${JSON.stringify(download)}).click()`);
        await told(download);
        assert.equal(await text("#trail"), "C:WindowsSoftwareDistributionDownload");
        await page.press("Escape");
        await told("C:\\Windows");
        await page.press("Escape");
        await steps(1);
      });

      await t.test("a row of a list leads to the map, and back", async () => {
        await page.open(DEMO);
        await page.wait(READY);
        const text = (css) => page.run(`return document.querySelector(${JSON.stringify(css)})?.textContent`);
        const focus = () => page.run("return document.activeElement.id || document.activeElement.textContent");
        // A file is chosen in its folder.
        const file = "C:\\VMs\\workshop.vhdx";
        assert.equal(await text("#grown li button"), file);
        await page.click("#grown li button");
        await page.wait(`document.getElementById("back")`);
        assert.equal(await text("#details .title"), file);
        assert.equal(await text("#trail"), "C:VMs");
        assert.equal(await page.run(`return document.getElementById("mark").hidden`), false);
        assert.equal(await focus(), "map");
        await page.click("#back");
        assert.equal(await focus(), file);
        // A folder fills the map.
        const folder = "C:\\Games\\Tidewick Hollow\\data";
        assert.equal(await text("#arrived li button"), folder);
        await page.click("#arrived li button");
        await page.wait(`document.querySelector("#details .title")?.textContent === ${JSON.stringify(folder)}`);
        assert.equal(await text("#trail"), "C:GamesTidewick Hollowdata");
        assert.equal(await text("#trail [aria-current]"), "data");
        // With another map, the way back is gone.
        await page.click("#trail button");
        await page.wait(`document.querySelectorAll("#trail li").length === 1`);
        assert.equal(await page.run(`return document.getElementById("back")`), null);
      });

      await t.test("the biggest new files are another view of what arrived", async () => {
        await page.open(DEMO);
        await page.wait(READY);
        const text = (css) => page.run(`return document.querySelector(${JSON.stringify(css)}).textContent`);
        const pressed = () => page.run(`return document.querySelector("#views [aria-pressed=true]").textContent`);
        const total = await text("#arrived-total");
        assert.equal(await pressed(), "Folders");
        await page.click("#views [value=files]");
        assert.equal(await pressed(), "Files");
        assert.equal(await text("#arrived-total"), total);
        let file = await text("#arrived li button");
        assert.match(file, /^C:\\Users\\alex\\Videos\\From my phone\\VID_\d+\.mp4$/);
        assert.match(await text("#arrived li:last-child"), /^\d+\.\d GB in \d+ other files$/);
        // The choice stays with another period, and a row works as the others do.
        await page.click("#lengths [value='720']");
        await page.wait(`document.getElementById("arrived-total").textContent !== ${JSON.stringify(total)}`);
        assert.equal(await pressed(), "Files");
        file = await text("#arrived li button");
        await page.click("#arrived li button");
        await page.wait(`document.getElementById("back")`);
        assert.equal(await text("#details .title"), file);
      });

      await t.test("a click chooses the biggest day, and another one goes back", async () => {
        await page.open(DEMO);
        await page.wait(READY);
        const text = (id) => page.run(`return document.getElementById("${id}").textContent`);
        const answer = await text("answer");
        const line = await text("biggest");
        const [, day, bytes] = /^The biggest day was (.+): (.+)\.$/.exec(line);
        await page.run(`const line = document.getElementById("biggest"); line.focus(); line.click()`);
        await page.wait(`document.getElementById("answer").textContent.startsWith("${bytes} arrived ")`);
        await page.wait(`document.getElementById("arrived-total").textContent.startsWith("${bytes} in ")`);
        // "since" if it is today.
        assert.match(await text("answer"), new RegExp(` (on|since) ${day}( after \\d\\d:\\d\\d)?$`));
        assert.equal(await text("biggest"), "Back to what arrived in the last 7 days");
        assert.equal(await page.run(`return document.activeElement.id`), "biggest");
        await page.run(`document.getElementById("biggest").click()`);
        await page.wait(`document.getElementById("answer").textContent === ${JSON.stringify(answer)}`);
        assert.equal(await text("biggest"), line);
        assert.equal(await page.run(`return document.activeElement.id`), "biggest");
      });

      await t.test("the answer as text", async () => {
        await page.open(DEMO);
        await page.wait(READY);
        const said = () => page.run(`return document.getElementById("copied").textContent`);
        const isSaid = `document.getElementById("copied").textContent`;
        await page.click("#as-text");
        await page.wait(`!document.getElementById("copy").disabled`);
        const text = await page.run(`return document.getElementById("text").value`);
        assert.match(text, /^C: since .+\n\d+\.\d GB free of 500\.0 GB\n\nARRIVED: \d+\.\d GB in \d+ files\n/);
        assert.match(text, /hiberfil\.sys \(Windows hibernation file\)\n/);
        // What is copied is what is in the box, with the changes.
        await page.run(`navigator.clipboard.writeText = async (text) => { window.copied = text };
          document.getElementById("text").value = "changed"`);
        await page.click("#copy");
        await page.wait(isSaid);
        assert.equal(await said(), "Copied.");
        assert.equal(await page.run("return window.copied"), "changed");
        // If the browser refuses, the text is selected.
        await page.run(`navigator.clipboard.writeText = async () => { throw new Error() }`);
        await page.click("#copy");
        await page.wait(`${isSaid}.includes("Ctrl+C")`);
        const selected = `const text = document.getElementById("text");
          return document.activeElement === text && text.value.slice(text.selectionStart, text.selectionEnd)`;
        assert.equal(await page.run(selected), "changed");
        // Escape closes the box, and the text is gone. The browser says so a moment after it is closed.
        await page.press("Escape");
        await page.wait(`!document.getElementById("box").open && !document.getElementById("text").value`);
        assert.equal(await page.run(`return document.getElementById("text").value`), "");
        assert.equal(await page.run(`return document.activeElement.id`), "as-text");
      });

      await t.test("read again, and what changed", async () => {
        await page.open(DEMO);
        await page.wait(READY);
        const text = (css) => page.run(`return document.querySelector(${JSON.stringify(css)})?.textContent`);
        const hidden = (id) => page.run(`return document.getElementById("${id}").hidden`);
        assert.equal(await text("#tabs"), "ArrivedAgeDownloaded");
        assert.equal(await hidden("changes"), true);
        // What it does, for a screen reader too.
        const about = await page.run(`const again = document.getElementById("again");
          return document.getElementById(again.getAttribute("aria-describedby")).textContent`);
        assert.equal(about, "Compares with this reading. Nothing is saved.");

        await page.click("#again");
        await page.wait(`document.querySelector("#new li")`);
        assert.match(await text("#answer"), /^Since \d\d:\d\d: \d+\.\d GB new or grown, \d+\.\d GB gone$/);
        assert.match(await text("#files"), /^C: has \d+\.\d GB free of 500\.0 GB, \d+\.\d GB less than at \d\d:\d\d\.$/);
        assert.equal(await text("#also"), "Separately, 1 file shrank by 754 MB in all.");
        assert.equal(await text("#spoken"), `${await text("#answer")} ${await text("#also")}`);
        // Never on the page together with the two answers, or with their slider.
        for (const id of ["lists", "period", "lengths", "old-key"]) assert.equal(await hidden(id), true, id);
        assert.equal(await hidden("changes"), false);
        assert.match(await text("#lit"), /^New or grown since \d\d:\d\d$/);
        const tabs = () => page.run(`return [...document.querySelectorAll("#tabs [role=tab]")]
          .map((tab) => [tab.textContent, tab.getAttribute("aria-selected"), tab.tabIndex])`);
        assert.deepEqual(await tabs(), [["Arrived", "false", -1], ["Changes", "true", 0], ["Age", "false", -1], ["Downloaded", "false", -1]]);
        assert.equal(await page.run("return document.activeElement.textContent"), "Changes");
        assert.equal(await page.run(`return document.getElementById("panel").getAttribute("aria-labelledby")`), "tab-changed");
        assert.match(await text("#new-total"), / in 8 files$/);
        assert.match(await text("#grew-total"), / in 2 files$/);
        assert.equal(await text("#shrank-total"), "754 MB in 1 file");
        assert.match(await text("#gone-total"), / in 26 files$/);
        assert.equal(await text("#new li button"), "C:\\Games\\Tidewick Hollow\\data\\patch-01.pak");
        assert.equal(await text("#grew li button"), "C:\\VMs\\workshop.vhdx");
        // Pink marks the folders that something is gone from, says how much, and changes nothing else.
        const marked = () => page.run(`return [...document.querySelectorAll("#gone-marks .lost")].map(({ style: mark }) =>
          [...document.querySelectorAll(".block")].filter(({ style }) =>
            ["left", "top", "width", "height"].every((side) => style[side] === mark[side]))
            .map((block) => block.querySelector(".name")?.textContent ?? ""))`);
        const places = (await marked()).flat();
        assert.ok(places.some((name) => /^Downloads.* · \d+(\.\d)? [MG]B gone$/.test(name)), places.join("\n"));
        assert.equal(places.length, 2);
        assert.equal(await text("#gone-here"), "Gone");
        assert.equal(await hidden("gone-key"), false);
        assert.match(await text("#gone"), /C:\\Users\\alex\\Downloads/);
        // The large ones by name, largest first, also from a folder that is gone too. The rest is counted.
        const gone = await page.run(`return [...document.querySelectorAll("#gone-files li")].map((row) => row.textContent)`);
        assert.equal(gone.length, 26);
        assert.ok(gone.includes("388 MBC:\\Users\\alex\\AppData\\Local\\Inkwren\\app-2.0.0\\resources.pak"), gone.join("\n"));
        assert.equal(gone.at(-1), "188 KB in 1 other file");
        const megabytes = gone.slice(0, -1).map((row) => parseFloat(row));
        assert.deepEqual(megabytes, megabytes.toSorted((a, b) => b - a));
        assert.equal(await hidden("gone-named"), false);
        assert.match(await text("#gone-folders"), /The same total again, so don't add the two up\./);
        // Every row leads to the folder it was in, and there the line above the map has the amount.
        assert.equal(await page.run(`return document.querySelectorAll("#gone-files li button").length`), 25);
        assert.equal(await page.run(`return document.querySelectorAll("#gone li button").length`), 2);
        const told = (title) => page.wait(`document.querySelector("#details .title")?.textContent === ${JSON.stringify(title)}`);
        await page.run(`[...document.querySelectorAll("#gone li button")].find((row) => row.textContent.endsWith("Downloads")).click()`);
        await told("C:\\Users\\alex\\Downloads");
        await page.wait(`/ gone from it\\.$/.test(document.getElementById("arrived-in").textContent)`);
        assert.match(await text("#gone-here"), /^Gone, \d+(\.\d)? [MG]B from Downloads itself$/);
        assert.deepEqual(await marked(), []);
        await page.click("#back");
        // The folder of this one is gone too, so it leads to the nearest one that is still there.
        await page.run(`[...document.querySelectorAll("#gone-files li button")].find((row) => row.textContent.endsWith("resources.pak")).click()`);
        await told("C:\\Users\\alex\\AppData\\Local\\Inkwren");
        await page.click("#trail button");
        await page.wait(`document.querySelectorAll("#trail li").length === 1`);
        await page.wait(`document.querySelectorAll("#gone-marks .lost").length === 2`);
        // The map lights what is new or grew, and a row leads to it.
        assert.match(await text("#blocks"), / GB new or grown/);
        assert.doesNotMatch(await text("#blocks"), /arrived/);
        await page.click("#grew li button");
        await page.wait(`document.getElementById("back")`);
        assert.match(await text("#arrived-in"), /^It grew by 6\.4 GB since \d\d:\d\d\.$/);
        await page.click("#back");
        assert.equal(await page.run("return document.activeElement.textContent"), "C:\\VMs\\workshop.vhdx");

        // The other tab is the page as before.
        await page.click("#tab-arrived");
        await page.wait(`document.getElementById("answer").textContent.includes("arrived")`);
        assert.equal(await hidden("changes"), true);
        assert.equal(await hidden("lists"), false);
        assert.equal(await text("#lit"), "Arrived");
        // Pink is only in the comparison.
        assert.equal(await hidden("gone-key"), true);
        assert.deepEqual(await marked(), []);
        assert.doesNotMatch(await text("#blocks"), /gone/);
        assert.match(await text("#also"), /^Separately, \d+ large files may have grown\.$/);
        assert.equal(await text("#spoken"), `${await text("#answer")}. ${await text("#also")}`);
        assert.deepEqual(await tabs(), [["Arrived", "true", 0], ["Changes", "false", -1], ["Age", "false", -1], ["Downloaded", "false", -1]]);

        // With the keyboard. The folder, the mark and the place on the page stay, and the map is not
        // made again.
        await page.click("#trail button");
        await page.wait(`document.querySelectorAll("#trail li").length === 1`);
        await page.run(`document.querySelector(".block.open").click()`);
        await page.wait(`document.querySelectorAll("#trail li").length > 1`);
        await page.run(`document.querySelector(".block:not(.folder)").click()`);
        await page.wait(`!document.getElementById("mark").hidden && document.getElementById("arrived-in")?.textContent`);
        await page.run(`document.querySelector("#blocks .block").isSame = true; scrollTo(0, 30);
          document.getElementById("tab-arrived").focus({ preventScroll: true })`);
        const place = () => page.run(`return [scrollY, document.getElementById("trail").textContent,
          document.getElementById("mark").getAttribute("style"), document.getElementById("mark").hidden,
          document.querySelector("#details .title").textContent, document.querySelector("#blocks .block").isSame]`);
        const here = await place();
        assert.deepEqual([here[0], here[3], here[5]], [30, false, true]);
        for (const [key, name, start, said] of [
          ["ArrowRight", "changed", "Since ", " since "],
          ["ArrowRight", "age", "", "Not changed for "],
          ["ArrowRight", "downloaded", "", " marked as downloaded"],
          ["ArrowRight", "arrived", "", " arrived "],
          ["End", "downloaded", "", " marked as downloaded"],
          ["Home", "arrived", "", " arrived "],
          ["ArrowLeft", "downloaded", "", " marked as downloaded"],
          ["ArrowLeft", "age", "", "Not changed for "],
          ["ArrowLeft", "changed", "Since ", " since "],
        ]) {
          await page.press(key);
          assert.equal(await page.run("return document.activeElement.id"), `tab-${name}`);
          await page.wait(`document.getElementById("arrived-in").textContent.includes("${said}")`);
          assert.equal((await text("#answer")).startsWith("Since "), start !== "");
          assert.deepEqual(await place(), here);
        }
        await page.click("#trail button");
        await page.wait(`document.querySelectorAll("#trail li").length === 1`);

        // The copied text has one more line, after the two answers.
        await page.click("#as-text");
        await page.wait(`!document.getElementById("copy").disabled`);
        const copied = await page.run(`return document.getElementById("text").value`);
        assert.match(copied, /^C: since .+\n\d+\.\d GB free of 500\.0 GB, \d+\.\d GB less than at \d\d:\d\d\n/);
        assert.match(copied, /\nCHANGED SINCE \d\d:\d\d: \d+\.\d GB new or grown, 1\.8 GB gone, 754 MB less in files that shrank\n$/);
        await page.press("Escape");
        await page.wait(`!document.getElementById("box").open`);

        // At once again: nothing changed.
        await page.click("#again");
        await page.wait(`document.getElementById("answer").textContent.startsWith("Nothing changed")`);
        assert.match(await text("#answer"), /^Nothing changed since \d\d:\d\d\.$/);
        assert.equal(await text("#new-total"), "nothing");
        assert.equal(await text("#gone-total"), "nothing");
        assert.deepEqual([await hidden("gone-named"), await hidden("gone-folders")], [true, true]);
        assert.equal(await hidden("error"), true);
      });

      await t.test("how old everything is", async () => {
        await page.open(DEMO);
        await page.wait(READY);
        const text = (css) => page.run(`return document.querySelector(${JSON.stringify(css)})?.textContent`);
        const parts = () => page.run(`return [...document.querySelectorAll(".block")].map((block) =>
          [block.dataset.step ?? "", block.className, block.querySelector(".part")?.getAttribute("style") ?? ""].join())`);
        const steps = () => page.run(`return [...document.querySelectorAll(".block:not(.open)")].map((block) => block.dataset.step)`);
        const arrived = await parts();
        await page.click("#tab-age");
        await page.wait(`document.querySelector("#age-key button")`);
        const rows = await page.run(`return [...document.querySelectorAll("#age-key button")].map((row) =>
          [row.querySelector("span").textContent, row.querySelector("b").textContent])`);
        const names = ["up to 30 days", "30 days to 6 months", "6 months to 1 year", "1 to 2 years", "more than 2 years", "unknown"];
        assert.deepEqual(rows.map(([name]) => name), names);
        assert.equal(await text("#answer"), `${rows[4][1]} has not changed for more than 2 years`);
        assert.match(await text("#files"), /^In \d+ files on C:, which has /);
        assert.equal(await text("#spoken"), `${await text("#answer")}. ${await text("#also")}`);
        // Nothing of the other tab, and no control that means nothing here.
        const isHidden = `return ["lengths", "shown", "old-key", "gone-key", "period", "lists", "changes", "as-text", "downloads"]
          .every((id) => document.getElementById(id).hidden)`;
        assert.equal(await page.run(isHidden), true);
        assert.equal(await text("#biggest"), "");
        // Every step is on the map, and so are blocks with more than one.
        const all = await steps();
        assert.deepEqual([...new Set(all)].toSorted(), ["0", "1", "2", "3", "4", "5", "mixed"]);
        assert.doesNotMatch(await text("#blocks"), /arrived|lit/);

        // One step alone, and all again.
        await page.click("#age-key [value='4']");
        await page.wait(`document.querySelector("[data-step=none]")`);
        assert.equal(await text("#spoken"), "Only what has not changed for more than 2 years is lit on the map.");
        assert.equal(await page.run(`return document.querySelector("#age-key [aria-pressed=true]").value`), "4");
        const lit = await steps();
        assert.deepEqual([...new Set(lit)].toSorted(), ["4", "mixed", "none"]);
        assert.deepEqual(lit.flatMap((step, at) => (step === "4" ? [at] : [])), all.flatMap((step, at) => (step === "4" ? [at] : [])));
        assert.match(await text("#blocks"), /Windows · \d+\.\d GB lit/);
        // The others are grey, and nothing on this map has the orange of what arrived.
        const colours = await page.run(`return [...new Set([...document.querySelectorAll("[data-step=none] .part")]
          .map((part) => [getComputedStyle(part).backgroundColor, getComputedStyle(part).backgroundImage].join()))]`);
        assert.deepEqual(colours, ["rgba(0, 0, 0, 0),none"]);
        await page.click("#age-key [value='4']");
        await page.wait(`!document.querySelector("[data-step=none]")`);
        assert.deepEqual(await steps(), all);

        // Which date counts: a copy has an old last change, and the virtual disk an old arrival.
        const file = async (folders, name) => {
          await page.click("#trail li:first-child button").catch(() => {});
          await page.wait(`document.querySelectorAll("#trail li").length === 1`);
          const block = (name) => `[...document.querySelectorAll(".block")].find((block) =>
            block.querySelector(".name")?.firstChild.data.startsWith("${name}"))`;
          for (const folder of folders) {
            await page.wait(block(folder));
            await page.run(`${block(folder)}.click()`);
            await page.wait(`document.querySelector("#trail [aria-current]").textContent === "${folder}"`);
          }
          await page.wait(block(name));
          await page.run(`${block(name)}.click()`);
          await page.wait(`document.querySelector("#details .title")?.textContent.includes("${name}")`);
          return text("#arrived-in");
        };
        assert.equal(await file(["VMs"], "workshop.vhdx"), "Not changed for up to 30 days, since its last change.");
        assert.equal(await file(["Videos", "From my phone"], "VID_"), "Not changed for up to 30 days, since it arrived.");
        assert.match(await file(["Pictures", "Action camera"], "GO00"), /^For how long it has not changed is unknown/);
        await page.click("#trail li:first-child button");
        await page.wait(`document.querySelectorAll("#trail li").length === 1`);
        // A folder says all steps, the oldest first.
        await page.press("ArrowRight");
        await page.wait(`document.getElementById("arrived-in")?.textContent`);
        assert.match(await text("#arrived-in"), /^\d+(\.\d)? [MG]B not changed for 1 to 2 years, .* for up to 30 days, 2\.\d GB unknown\.$/);
        // The other tab is as it was.
        await page.click("#tab-arrived");
        await page.wait(`!document.querySelector("[data-step]")`);
        assert.deepEqual(await parts(), arrived);
      });

      await t.test("what is marked as downloaded", async () => {
        await page.open(DEMO);
        await page.wait(READY);
        const text = (css) => page.run(`return document.querySelector(${JSON.stringify(css)})?.textContent`);
        const parts = () => page.run(`return [...document.querySelectorAll(".block")].map((block) =>
          [block.className, block.querySelector(".part")?.getAttribute("style") ?? "", block.textContent].join())`);
        const colour = () => page.run(`return getComputedStyle(document.querySelector(".some > .part, .full > .part")).backgroundColor`);
        const [arrived, orange] = [await parts(), await colour()];
        // With a kind lit, nothing of that is left in this tab, and it is there again afterwards.
        await page.click(`#kinds [value="Videos"]`);
        await page.wait(`document.getElementById("lit").textContent.startsWith("Only")`);
        await page.click("#tab-downloaded");
        await page.wait(`document.querySelector("#marked li")`);
        const about = /^At least (\d+\.\d GB) is marked as downloaded$/.exec(await text("#answer"));
        assert.ok(about, await text("#answer"));
        assert.match(await text("#files"), /^In \d+ files on C:, which has /);
        assert.equal(await text("#lit"), "Marked as downloaded");
        assert.equal(await text("#spoken"), `${await text("#answer")}. ${await text("#also")}`);
        assert.equal(await page.run(`return ["all", "lengths", "old-key", "gone-key", "age-key", "period", "lists", "changes", "as-text"]
          .every((id) => document.getElementById(id).hidden)`), true);
        assert.notEqual(await colour(), orange);
        // Some of the folder is marked, and nothing of the games is.
        assert.match(await text("#blocks"), /Downloads · \d+\.\d GB marked/);
        assert.doesNotMatch(await text("#blocks"), /arrived|lit|Games · /);
        // The page never says that the rest was not downloaded.
        assert.doesNotMatch(await page.run("return document.body.innerText"), /not downloaded/);

        const rows = await page.run(`return [...document.querySelectorAll("#marked li")].map((row) => row.textContent)`);
        assert.equal(rows.length, 101);
        assert.match(rows.at(-1), /^\d+\.\d GB in \d+ other files$/);
        const file = await text("#marked li button");
        assert.match(file, /^C:\\Users\\alex\\Downloads\\/);
        await page.click("#marked li button");
        await page.wait(`document.getElementById("back") && document.getElementById("arrived-in").textContent`);
        assert.equal(await text("#details .title"), file);
        assert.equal(await text("#arrived-in"), "It is marked as downloaded.");
        // Another map leaves the list as it is, so the way back stays.
        await page.click("#back");
        assert.equal(await page.run("return document.activeElement.textContent"), file);
        await page.click("#trail li:first-child button");
        await page.wait(`document.querySelectorAll("#trail li").length === 1`);
        const games = `[...document.querySelectorAll(".block")].find((block) => block.querySelector(".name")?.firstChild.data === "Games")`;
        await page.wait(games);
        await page.run(`${games}.click()`);
        await page.wait(`document.getElementById("arrived-in")?.textContent === "Nothing in it is marked as downloaded."`);
        await page.run(`document.querySelector(".block:not(.folder)").click()`);
        await page.wait(`/^It is not marked as downloaded, which does not say/.test(document.getElementById("arrived-in")?.textContent)`);
        await page.click("#trail li:first-child button");
        await page.wait(`document.querySelectorAll("#trail li").length === 1`);

        await page.click("#tab-arrived");
        await page.wait(`document.getElementById("lit").textContent.startsWith("Only videos")`);
        await page.click("#all");
        await page.wait(`document.getElementById("lit").textContent === "Arrived"`);
        assert.deepEqual([await parts(), await colour()], [arrived, orange]);
      });

      await t.test("inside another page", async () => {
        await page.open("/embed");
        await page.frame();
        await page.wait(READY);
        // A row scrolls this page to the map, and not the one around it.
        await page.click("#grown li:last-child button");
        await page.wait(`document.getElementById("back")`);
        const top = await page.run(`return document.getElementById("map").getBoundingClientRect().top`);
        assert.ok(top >= 0 && top < 200, `the map is at ${top}`);
        // Browsers differ in whether this page may copy, but it always says what happened.
        await page.click("#as-text");
        await page.wait(`!document.getElementById("copy").disabled`);
        await page.click("#copy");
        await page.wait(`/^Copied|Ctrl\\+C/.test(document.getElementById("copied").textContent)`);
      });

      await t.test("a picture if it can't run", async () => {
        for (const [address, text] of [
          [DEMO, "does not work in this browser"],
          [`${DEMO}?noscript`, "needs JavaScript"],
        ]) {
          isBroken = address === DEMO;
          await page.open(address);
          await page.wait(`document.getElementById("why").textContent.includes("${text}")`);
          await page.wait(`document.querySelector("#fallback img").naturalWidth > 0`);
          assert.equal(await page.run(`return document.getElementById("drive").hidden`), true);
          assert.equal(await page.run(`return document.getElementById("fallback").hidden`), false);
          isBroken = false;
        }
      });
    } finally {
      await page.close();
    }
  });
}
