// The page's own logic, without a browser: node --test ui/page-tests/page.test.mjs

import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";

// Summer time starts on March 29 and ends on October 25, in 2026.
process.env.TZ = "Europe/Berlin";

const { chainName, nextBlock, within } = await import("../page/map.js");
const { changed, count, date, dates, filesOf, gaps, moment, place, safe, size, space, spaceSince } =
  await import("../page/text.js");
const { bars, biggestOf, dayStarts, daysIn, last, moved, position, words } = await import(
  "../page/time.js"
);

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
    space: (text) => {
      const [free, total] = text.split(" ").map(Number);
      return space({ free, total });
    },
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
  // All of it is before the slider.
  const old = { from: days[0] - 48 * HOUR, until: days[0] - 24 * HOUR };
  assert.deepEqual(moved(old, "from", 5, days, NOW), old);
});

test("the days of a period", () => {
  const at = (...time) => new Date(2026, ...time).getTime();
  // "The last 7 days" starts in the middle of a day, and so does what is counted.
  const week = daysIn(last(7 * 24, NOW), NOW);
  assert.deepEqual(week, [NOW - 7 * 24 * HOUR, ...dayStarts(NOW, 7)]);
  // An end in the middle of a day cuts the last day.
  const cut = { from: at(11, 3, 9), until: at(11, 5, 18) };
  assert.deepEqual(daysIn(cut, NOW), [at(11, 3, 9), at(11, 4), at(11, 5)]);
  // An end at midnight does not begin another day.
  assert.deepEqual(daysIn({ from: at(11, 3), until: at(11, 5) }, NOW), [at(11, 3), at(11, 4)]);
  const years = dayStarts(NOW, 1826);
  assert.deepEqual(daysIn({ from: years[0], until: null }, NOW), years);
});

test("days of 23 and 25 hours are one day", () => {
  for (const [month, day, hours] of [[2, 29, 23], [9, 25, 25]]) {
    const [before, from, until, after] = [-1, 0, 1, 2].map((more) =>
      new Date(2026, month, day + more).getTime(),
    );
    assert.equal(until - from, hours * HOUR);
    assert.deepEqual(daysIn({ from: before, until: after }, NOW), [before, from, until]);
    assert.deepEqual(daysIn({ from, until }, NOW), []);
  }
});

test("one day has no biggest day", () => {
  const today = new Date(2026, 11, 19).getTime();
  assert.deepEqual(daysIn(last(24, NOW), NOW), []);
  assert.deepEqual(daysIn({ from: today, until: null }, NOW), []);
  assert.deepEqual(daysIn({ from: today - 24 * HOUR, until: today }, NOW), []);
});

test("the biggest day", () => {
  const starts = dayStarts(NOW, 4);
  const find = (bytes, until = null) => biggestOf(starts, bytes.map((bytes) => ({ bytes })), until);
  assert.deepEqual(find([1, 9, 3, 0]), { bytes: 9, day: { from: starts[1], until: starts[2] } });
  // The later one of two.
  assert.equal(find([9, 1, 9, 2]).day.from, starts[2]);
  // The last day goes on until the period ends.
  assert.deepEqual(find([0, 0, 0, 5]).day, { from: starts[3], until: null });
  assert.deepEqual(find([0, 0, 0, 5], NOW - HOUR).day, { from: starts[3], until: NOW - HOUR });
  assert.equal(find([0, 0, 0, 0]), null);
  assert.equal(biggestOf([], [], null), null);
});

test("the period in words", () => {
  const day = (day) => new Date(2026, 11, day).getTime();
  assert.equal(words(last(24, NOW), NOW), "in the last 24 hours");
  assert.equal(words(last(168, NOW), NOW), "in the last 7 days");
  assert.equal(words({ from: day(3), until: null }, NOW), "since Dec 3");
  assert.equal(words({ from: day(3), until: day(10) }, NOW), "from Dec 3 to Dec 9");
  assert.equal(words({ from: day(3), until: day(4) }, NOW), "on Dec 3");
  const cut = new Date(2026, 11, 3, 14, 5).getTime();
  assert.equal(words({ from: cut, until: day(4) }, NOW), "on Dec 3 after 14:05");
  const before = [new Date(2025, 2, 30, 7, 30), new Date(2025, 2, 31)].map(Number);
  assert.equal(words({ from: before[0], until: before[1] }, NOW), "on Mar 30 2025 after 07:30");
});

test("kinds inside of a sentence", () => {
  assert.equal(filesOf("Music and sound"), "music and sound");
  assert.equal(filesOf("Other"), "other files");
  // The one kind with words of its own here is written as in Rust.
  const words = read("../../crates/arrivals/src/categories.rs");
  assert.ok(words.includes('Category::Other => "Other"'));
});

test("how full a drive is", () => {
  const GB = 1024 ** 3;
  for (const [free, total, expected] of [
    [14.2 * GB, 476 * GB, "14.2 GB free of 476.0 GB"],
    [0, 476 * GB, "0 bytes free of 476.0 GB"],
    [700 * 1024 ** 2, 2048 * GB, "700 MB free of 2.0 TB"],
    [GB, GB, "1.0 GB free of 1.0 GB"],
  ]) assert.equal(space({ free, total }), expected);
});

test("the names of a chain are shortened from the left", () => {
  const names = ["AppData", "Local", "Google"];
  const fit = (room) => chainName(names, room, (text) => text.length);
  assert.equal(fit(24), "AppData › Local › Google");
  assert.equal(fit(23), "… › Local › Google");
  assert.equal(fit(17), "… › Google");
  // The last one always stays, and the page cuts its end if it has to.
  assert.equal(fit(-5), "… › Google");
  assert.equal(chainName(["Google"], 0, (text) => text.length), "Google");
});

test("what is gone from a block is all that is gone inside it", () => {
  const blocks = [null, 0, 1, 1, 0].map((inside) => ({ inside }));
  const own = [5, 10, 0, 100, 1000];
  assert.deepEqual(blocks.map((_, at) => within(blocks, own, at)), [1115, 110, 0, 100, 1000]);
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

test("what changed since a first reading, in words", () => {
  const part = (files, bytes) => ({ total: { files, bytes } });
  const none = part(0, 0);
  const all = { new: part(2, 3 * 2 ** 30), grew: part(1, 2 ** 30), shrank: part(1, 2 ** 20), gone: part(5, 2 ** 31) };
  assert.equal(changed(all), "4.0 GB new or grown, 2.0 GB gone, 1 MB less in files that shrank");
  // The page says what shrank in a line of its own.
  assert.equal(changed(all, false), "4.0 GB new or grown, 2.0 GB gone");
  assert.equal(changed({ new: none, grew: none, shrank: none, gone: part(1, 0) }), "0 bytes gone");
  assert.equal(changed({ new: none, grew: none, shrank: none, gone: none }), "");
  assert.equal(moment(NOW - HOUR, NOW), "11:00");
  assert.equal(moment(NOW - 24 * HOUR, NOW), "Dec 18 12:00");
  assert.equal(moment(new Date(2025, 11, 31, 23, 59).getTime(), NOW), "Dec 31 2025 23:59");
  const drive = (free) => ({ free, total: 500 * 2 ** 30 });
  assert.equal(spaceSince([drive(5 * 2 ** 30), drive(2 ** 30)], "11:00"), "4.0 GB less than at 11:00");
  assert.equal(spaceSince([drive(2 ** 30), drive(5 * 2 ** 30)], "11:00"), "4.0 GB more than at 11:00");
  assert.equal(spaceSince([drive(1), drive(1)], "11:00"), "the same as at 11:00");
  assert.equal(spaceSince([null, drive(1)], "11:00"), "");
});
