// The WebAssembly must give the same answers as the same code on a normal computer. Build it first,
// with build.mjs, and then: node --test ui/demo/tests/demo.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { biggestOf, dayStarts, daysIn, last } from "../../page/time.js";
import { Demo, initSync } from "../../target/demo/whatfilled_demo.js";

const read = (path) => readFileSync(new URL(path, import.meta.url));
const json = (name) => JSON.parse(read(`${name}.json`));
/** Also in answers.rs. */
const NOW = 1_781_600_000_000;

initSync({ module: read("../../target/demo/whatfilled_demo_bg.wasm") });

test("the same answers as without WebAssembly", () => {
  const demo = new Demo(NOW);
  const expected = json("answers");
  json("questions").forEach((question, at) => {
    // Reads the disk again, as in answers.rs.
    if (question.again) {
      demo.again(question.again);
      return assert.equal(expected[at], true, `question ${at}`);
    }
    const answer = JSON.parse(demo.ask(JSON.stringify(question)));
    assert.deepEqual(answer, expected[at], `question ${at}`);
  });
});

test("the last 7 days always have something in them", () => {
  const demo = new Demo(Date.now());
  const ask = (question) => JSON.parse(demo.ask(JSON.stringify(question))).ok;
  const { now, unreadable, space, total } = ask({ ask: "drive" });
  assert.equal(unreadable, 0);
  // How full it is fits its files.
  assert.deepEqual(space, { free: 500 * 2 ** 30 - total.bytes, total: 500 * 2 ** 30 });
  const lists = ask({ ask: "lists", from: now - 7 * 86_400_000 });
  assert.ok(lists.arrived.total.bytes > 100 * 2 ** 30);
  assert.ok(lists.may_have_grown.files.some((file) => file.path === "VMs\\workshop.vhdx"));
});

test("the biggest day has the same number after it is chosen", (t) => {
  const now = Date.now();
  const demo = new Demo(now);
  const ask = (question) => JSON.parse(demo.ask(JSON.stringify(question))).ok;
  const days = dayStarts(now, 1826);
  const periods = [
    last(7 * 24, now),
    last(30 * 24, now),
    { from: days[0], until: null },
    { from: days.at(-60) + 5_000_000, until: days.at(-3) },
    { from: days.at(-60) + 5_000_000, until: days.at(-3) + 5_000_000 },
  ];
  for (const period of periods) {
    const starts = daysIn(period, now);
    const asked = period.until === null ? starts : [...starts, period.until];
    const start = performance.now();
    const timeline = ask({ ask: "timeline", days: asked });
    t.diagnostic(`${starts.length} days: ${(performance.now() - start).toFixed(2)} ms`);
    const each = timeline.days.slice(0, starts.length);
    const { bytes, day } = biggestOf(starts, each, period.until);
    assert.equal(ask({ ask: "lists", ...day }).arrived.total.bytes, bytes);
    // The first day, which is cut in most of these periods.
    const first = ask({ ask: "lists", from: starts[0], until: starts[1] }).arrived.total;
    assert.equal(first.bytes, each[0].bytes);
    // The days are all of the period, and nothing else.
    const { from, until } = period;
    const { total } = ask({ ask: "lists", from, until }).arrived;
    assert.equal(each.reduce((sum, { bytes }) => sum + bytes, 0), total.bytes);
  }
});
