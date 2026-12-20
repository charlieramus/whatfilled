// The demo: the real parser as WebAssembly, on a disk that is made up.

import { show } from "./page.js";
import init, { Demo } from "./whatfilled_demo.js";

const status = document.getElementById("status");
try {
  status.textContent = "Loading…";
  await init();
  const demo = new Demo(Date.now());
  await show(async (question) => {
    const { ok, error } = JSON.parse(demo.ask(JSON.stringify(question)));
    if (error) throw new Error(error);
    return ok;
  });
  status.textContent = "";
} catch (error) {
  status.textContent = `The demo does not work in this browser: ${error.message ?? error}`;
}
