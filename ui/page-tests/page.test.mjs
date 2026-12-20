// The page's own logic, without a browser: node --test ui/page-tests/page.test.mjs

import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";

// Summer time starts on March 29 and ends on October 25, in 2026.
process.env.TZ = "Europe/Berlin";

const { nextBlock } = await import("../page/map.js");
const { count, date, dates, gaps, place, safe, size } = await import("../page/text.js");
const { bars, dayStarts, last, moved, position, words } = await import("../page/time.js");

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");
const HOUR = 3_600_000;
const NOW = new Date(2026, 11, 19, 12).getTime();

test("the same words as the command", () => {
  const missing = {
    unreadable: 1,
    arrived: { in_future: { files: 1, bytes: 2 ** 30 } },
    may_have_grown: { in_future: 1 },
  };
  // This one is put together in page.js.
  assert.ok(read("../page/page.js").includes("`${large}, there before and changed ${when}`"));
  const grown = `${count(1, "large file")}, there before and changed since`;
  const page = read("../page/index.html").replace(/\s+/g, " ");
  const sentences = [page, grown, ...gaps(missing)];
  const check = {
    size: (text) => size(Number(text)),
    files: (text) => count(Number(text), "file"),
    safe: (text) => safe(String.fromCodePoint(...text.split(" ").map((hex) => parseInt(hex, 16)))),
    date: (text) => {
      const [year, month, day, hour, minute, thisYear, withTime] = text.split(" ").map(Number);
      return date(new Date(year, month - 1, day, hour, minute), thisYear, withTime === 1);
    },
  };
  let checked = 0;
  for (const line of read("../../crates/cli/tests/words.txt").split(/\r?\n/)) {
    if (!line || line.startsWith("#")) continue;
    const [, kind, rest] = /^(\w+): (.*)$/.exec(line);
    if (kind === "sentence") {
      assert.ok(sentences.some((text) => text.includes(rest)), rest);
    } else {
      const [given, expected] = rest.split(" => ");
      assert.equal(check[kind](given), expected, line);
    }
    checked += 1;
  }
  assert.ok(checked > 30);
});

test("places are written as in the command", () => {
  assert.equal(place({ kind: "in", path: "a\\b" }, "C"), "C:\\a\\b");
  assert.equal(place({ kind: "elsewhere", path: "a\u202E" }, "D"), "elsewhere in D:\\a\uFFFD");
  const report = read("../../crates/cli/src/report.rs");
  for (const kind of ["ntfs", "unknown"]) assert.ok(report.includes(`"${place({ kind }, "C")}"`));
});

test("a short period shows the time", () => {
  const when = new Date(2026, 11, 18, 9, 5).getTime();
  assert.equal(dates(NOW - 48 * HOUR, NOW).one(when), "Dec 18 09:05");
  assert.equal(dates(NOW - 49 * HOUR, NOW).one(when), "Dec 18");
  assert.equal(dates(0, NOW).range([when, when + HOUR]), "Dec 18");
  assert.equal(dates(0, NOW).range([when, when + 24 * HOUR]), "Dec 18 to Dec 19");
});

test("days start at midnight, also when the clocks change", () => {
  const days = dayStarts(NOW, 365);
  assert.equal(days.length, 365);
  assert.equal(days.at(-1), new Date(2026, 11, 19).getTime());
  assert.ok(days.every((day) => new Date(day).getHours() === 0));
  const lengths = days.slice(1).map((day, at) => (day - days[at]) / HOUR);
  assert.deepEqual([...new Set(lengths)].sort(), [23, 24, 25]);
});

test("bars lose no days", () => {
  const days = Array.from({ length: 365 }, (_, at) => ({ bytes: at }));
  const total = (365 * 364) / 2;
  for (const most of [0, 1, 80, 300, 1000]) {
    const all = bars(days, most);
    assert.ok(all.length <= Math.max(1, most));
    assert.equal(all.reduce((sum, bar) => sum + bar.bytes, 0), total);
    assert.equal(all[0].first, 0);
    assert.equal(all.at(-1).end, 365);
  }
});

test("positions on the slider", () => {
  const days = dayStarts(NOW, 10);
  assert.equal(position(null, days, NOW), 10);
  assert.equal(position(0, days, NOW), 0);
  assert.equal(position(days[4], days, NOW), 4);
  assert.equal(position(days[4] + 6 * HOUR, days, NOW), 4.25);
  // Today is not over.
  assert.equal(position(days[9] + 6 * HOUR, days, NOW), 9.5);
});

test("handles never cross, and leave the other end alone", () => {
  const days = dayStarts(NOW, 10);
  const week = last(7 * 24, NOW);
  assert.deepEqual(moved(week, "from", 5, days, NOW), { from: days[5], until: null });
  assert.deepEqual(moved(week, "until", 6, days, NOW), { from: week.from, until: days[6] });
  assert.equal(moved(week, "until", 10, days, NOW).until, null);
  const day = { from: days[3], until: days[4] };
  assert.deepEqual(moved(day, "from", 8, days, NOW), day);
  assert.deepEqual(moved(day, "until", 0, days, NOW), day);
  // A start before the slider stays where it is while the end moves.
  const all = { from: 0, until: null };
  assert.deepEqual(moved(all, "until", 2, days, NOW), { from: 0, until: days[2] });
});

test("the period in words", () => {
  const day = (day) => new Date(2026, 11, day).getTime();
  assert.equal(words(last(24, NOW), NOW), "in the last 24 hours");
  assert.equal(words(last(168, NOW), NOW), "in the last 7 days");
  assert.equal(words({ from: day(3), until: null }, NOW), "since Dec 3");
  assert.equal(words({ from: day(3), until: day(10) }, NOW), "from Dec 3 to Dec 9");
  assert.equal(words({ from: day(3), until: day(4) }, NOW), "on Dec 3");
});

test("arrow keys go to the block beside", () => {
  const blocks = [
    { inside: null, rect: [0, 0, 100, 100] },
    { inside: 0, rect: [0, 0, 50, 100] },
    { inside: 0, rect: [50, 0, 50, 50] },
    { inside: 0, rect: [50, 50, 50, 50] },
    { inside: 1, rect: [0, 20, 50, 80] },
  ];
  const keys = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"];
  const from = (at) => keys.map((key) => nextBlock(blocks, at, key));
  assert.deepEqual(from(1), [null, 2, null, null]);
  assert.deepEqual(from(2), [1, null, null, 3]);
  assert.deepEqual(from(3), [1, null, 2, null]);
  assert.deepEqual(from(4), [null, null, null, null]);
  assert.equal(nextBlock(blocks, 1, "a"), null);
});

test("text from the drive can't become HTML or a script", () => {
  const ways = /innerHTML|outerHTML|insertAdjacentHTML|document\.write|srcdoc|\beval\b|Function\(/;
  for (const name of readdirSync(new URL("../page", import.meta.url))) {
    const text = read(`../page/${name}`);
    assert.doesNotMatch(text, ways, name);
    // Nothing from another site, and nothing that the window's rules would stop.
    if (!name.endsWith(".svg")) assert.doesNotMatch(text, /https?:|\sstyle=|\son\w+=/, name);
  }
});
