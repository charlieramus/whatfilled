// The WebAssembly must give the same answers as the same code on a normal computer. Build it first,
// with build.mjs, and then: node --test ui/demo/tests/demo.test.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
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
    const answer = JSON.parse(demo.ask(JSON.stringify(question)));
    assert.deepEqual(answer, expected[at], `question ${at}`);
  });
});

test("the last 7 days always have something in them", () => {
  const demo = new Demo(Date.now());
  const ask = (question) => JSON.parse(demo.ask(JSON.stringify(question))).ok;
  const { now, unreadable } = ask({ ask: "drive" });
  assert.equal(unreadable, 0);
  const lists = ask({ ask: "lists", from: now - 7 * 86_400_000 });
  assert.ok(lists.arrived.total.bytes > 100 * 2 ** 30);
  assert.ok(lists.may_have_grown.files.some((file) => file.path === "VMs\\workshop.vhdx"));
});
