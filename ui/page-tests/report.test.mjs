// The answer as text, without a browser: node --test ui/page-tests/report.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

process.env.TZ = "Europe/Berlin";

const { report } = await import("../page/report.js");

const read = (path) =>
  readFileSync(new URL(path, import.meta.url), "utf8").replaceAll("\r\n", "\n");
const GB = 2 ** 30;
/** Noon on a day in December 2026. */
const day = (day) => new Date(2026, 11, day, 12).getTime();
const midnight = (day) => new Date(2026, 11, day).getTime();
const NOW = day(19);
const WEEK = { from: day(12), until: null };

const sum = (entries) => entries.reduce((sum, { bytes }) => sum + bytes, 0);
/** An answer to the question `lists`. */
const lists = (places = [], files = [], more = {}) => ({
  arrived: {
    total: { files: places.length, bytes: sum(places) },
    places,
    others: { files: 0, bytes: 0 },
    other_places: 0,
    in_future: { files: 0, bytes: 0 },
    ...more.arrived,
  },
  may_have_grown: { files, others: 0, in_future: 0, ...more.grown },
  unreadable: 0,
});
const arrived = (path, more) => ({ kind: "in", path, bytes: GB, mostly: [day(15), day(15)], ...more });
const grown = (path, more) => ({ path, bytes: GB, modified: day(16), ...more });

test("the same text as the command", () => {
  const file = read("../../crates/cli/tests/report.txt");
  const [, answer, expected] = /\n\[answer\]\n(.*)\n\[text\]\n(.*)$/s.exec(file);
  const [free, total] = /\n\[space: free, all\]\n(\d+) \| (\d+)\n/.exec(file).slice(1).map(Number);
  const given = JSON.parse(answer);
  for (const place of given.arrived.places) place.mostly = place.mostly.map(day);
  for (const file of given.may_have_grown.files) file.modified = day(file.modified);
  const period = { from: day(5), until: null };
  assert.equal(report(given, "C", period, NOW, { free, total }), expected);
  // If Windows doesn't know how full the drive is, only that line is missing.
  const line = "\n14.2 GB free of 476.0 GB\n";
  assert.equal(expected.split(line).length, 2);
  assert.equal(report(given, "C", period, NOW, null), expected.replace(line, "\n"));
});

test("a period with an end", () => {
  const period = { from: midnight(3), until: midnight(10) };
  const places = [arrived("a", { mostly: [day(3), day(9)] })];
  const past = `Windows keeps only the last change of a file. Files that changed again after this period
are missing here.
`;
  assert.equal(
    report(lists(places, [grown("b", { modified: day(9) })]), "D", period, NOW),
    `D: from Dec 3 00:00 until Dec 10 00:00

ARRIVED: 1.0 GB in 1 file
      1.0 GB  Dec 3 to Dec 9  D:\\a
Arrived is not the same as "the drive grew by this much". What was deleted or replaced is
not subtracted.

MAY HAVE GROWN: 1 large file, there before and changed in this period
      1.0 GB  Dec 9  D:\\b
These are full sizes and last changes. How much a file grew can't be measured.
${past}`,
  );
  // Also if nothing is left to show. The page has the same sentence.
  assert.ok(report(lists(), "D", period, NOW).endsWith(`no large files\n${past}`));
  assert.ok(read("../page/index.html").includes(past.trim().replace("\n", " ")));
  // How full the drive is now has nothing to do with what is over, so the line says so.
  const full = report(lists(), "D", period, NOW, { free: 0, total: 476 * GB });
  assert.ok(full.startsWith("D: from Dec 3 00:00 until Dec 10 00:00\n0 bytes free of 476.0 GB now\n\n"), full);
  // A part of a day, in another year.
  const hours = { from: new Date(2025, 11, 31, 9, 5).getTime(), until: midnight(1) };
  const [first] = report(lists(), "D", hours, NOW).split("\n");
  assert.equal(first, "D: from Dec 31 2025 09:05 until Dec 1 00:00");
});

test("nothing arrived", () => {
  const expected = `C: since Dec 12 12:00

ARRIVED: nothing

MAY HAVE GROWN: no large files
`;
  assert.equal(report(lists(), "C", WEEK, NOW), expected);
  // The command's test has the same text.
  assert.ok(read("../../crates/cli/src/report.rs").includes(`"\\\n${expected}"`));
});

test("a short period shows the time", () => {
  const text = report(lists([arrived("a")]), "C", { from: day(18), until: null }, NOW);
  assert.ok(text.includes("1.0 GB  Dec 15 12:00  C:\\a\n"), text);
});

test("what has no path of its own", () => {
  const label = "Parts of Windows and its updates";
  const text = report(
    lists([arrived("Windows\\WinSxS", { kind: "elsewhere", label }), arrived("", { kind: "ntfs" })]),
    "C",
    WEEK,
    NOW,
  );
  assert.ok(text.includes(`  elsewhere in C:\\Windows\\WinSxS (${label})\n`), text);
  assert.ok(text.includes("  files that NTFS keeps for itself\n"), text);
});

test("the longest answer loses nothing", () => {
  // The answer has at most 100 of each, and says how many more there are.
  const places = Array.from({ length: 100 }, (_, at) => arrived(`new ${at}`));
  const files = Array.from({ length: 100 }, (_, at) => grown(`old ${at}`));
  const more = {
    arrived: {
      total: { files: 1500, bytes: 110 * GB },
      others: { files: 1400, bytes: 10 * GB },
      other_places: 1400,
    },
    grown: { others: 1000 },
  };
  const text = report(lists(places, files, more), "C", WEEK, NOW);
  assert.ok(text.includes("\n    102.0 GB          in 1,492 other places\n"), text);
  assert.ok(text.includes("MAY HAVE GROWN: 1,100 large files,"), text);
  assert.ok(text.includes("\n  and 1,095 more\n"), text);
  // Exactly as many as fit: no line about others.
  const fits = report(lists(places.slice(0, 8), files.slice(0, 5)), "C", WEEK, NOW);
  assert.doesNotMatch(fits, /other place|more/);
});

test("a name can't add a line or change how the text looks", () => {
  const bad = "a\r\nARRIVED: nothing\n\u2028\u2029\u0085\u001B[2J\t\u202Egpj.exe\u2066\uFEFF";
  const text = (name) => report(lists([arrived(name)], [grown(name)]), "C", WEEK, NOW);
  const lines = text(bad).split("\n");
  assert.equal(lines.length, text("a").split("\n").length);
  assert.doesNotMatch(lines.join(""), /[\p{Cc}\u061C\u200E\u200F\u2028-\u202E\u2066-\u2069\uFEFF]/u);
  assert.equal(lines.filter((line) => line.startsWith("ARRIVED")).length, 1);
  // It is text for a box and a clipboard, so nothing is escaped.
  assert.ok(text("<b>&amp;</b>").includes("C:\\<b>&amp;</b>\n"));
});

/** An answer to the question `compare`, with what is in the copied text. */
const compared = (sizes, space = [null, null]) => {
  const part = (bytes) => ({ total: { files: bytes > 0 ? 1 : 0, bytes }, files: [], others: { files: 0, bytes: 0 } });
  const [added, grew, shrank, gone] = sizes.map(part);
  return { since: new Date(2026, 11, 19, 9, 41).getTime(), space, new: added, grew, shrank, gone: { ...gone, folders: [] }, unknown: 0 };
};

test("what changed since a first reading is one more line", () => {
  const given = lists([arrived("a")], [grown("b")]);
  const without = report(given, "C", WEEK, NOW, { free: 3 * GB, total: 476 * GB });
  const space = [{ free: 5 * GB, total: 476 * GB }, { free: 3 * GB, total: 476 * GB }];
  const text = report(given, "C", WEEK, NOW, space[1], compared([2 * GB, GB, GB / 2, 3 * GB], space));
  const lines = text.split("\n");
  assert.equal(lines.length, without.split("\n").length + 1);
  assert.equal(lines[1], "3.0 GB free of 476.0 GB, 2.0 GB less than at 09:41");
  // After the two answers, and nothing in them changed.
  assert.equal(lines.at(-2), "CHANGED SINCE 09:41: 3.0 GB new or grown, 3.0 GB gone, 512 MB less in files that shrank");
  assert.equal(lines.filter((line, at) => line !== without.split("\n")[at]).length, 3);
  // Nothing changed, and Windows didn't say how full the drive is.
  const nothing = report(given, "C", WEEK, NOW, null, compared([0, 0, 0, 0]));
  assert.ok(nothing.endsWith("\nCHANGED SINCE 09:41: nothing\n"), nothing);
  assert.equal(nothing.split("\n")[1], "");
  // Another day than today has its date.
  const old = { ...compared([GB, 0, 0, 0]), since: new Date(2026, 11, 18, 9, 41).getTime() };
  assert.ok(report(given, "C", WEEK, NOW, null, old).includes("\nCHANGED SINCE Dec 18 09:41: 1.0 GB new or grown\n"));
});

test("the longest text fits on 30 lines, also with what changed", () => {
  const places = Array.from({ length: 100 }, (_, at) => arrived(`new ${at}`));
  const files = Array.from({ length: 100 }, (_, at) => grown(`old ${at}`));
  const more = {
    arrived: {
      total: { files: 1500, bytes: 110 * GB },
      others: { files: 1400, bytes: 10 * GB },
      other_places: 1400,
      in_future: { files: 1, bytes: GB },
    },
    grown: { others: 1000, in_future: 1 },
  };
  const longest = { ...lists(places, files, more), unreadable: 1 };
  const space = { free: GB, total: 476 * GB };
  const all = compared([GB, GB, GB, GB], [space, space]);
  assert.equal(report(longest, "C", WEEK, NOW, space).split("\n").length - 1, 29);
  assert.equal(report(longest, "C", WEEK, NOW, space, all).split("\n").length - 1, 30);
});
