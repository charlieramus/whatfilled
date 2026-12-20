// The demo: the real parser as WebAssembly, on a disk that is made up.

import { show } from "./page.js";

const fallback = document.getElementById("fallback");
try {
  // Not at the top of the file: if it can't be loaded, the page has to say so.
  const { default: init, Demo } = await import("./whatfilled_demo.js");
  await init();
  const demo = new Demo(Date.now());
  fallback.hidden = true;
  const ask = async (question) => {
    const { ok, error } = JSON.parse(demo.ask(JSON.stringify(question)));
    if (error) throw new Error(error);
    return ok;
  };
  // The same disk a little later, with some changes in it.
  const readAgain = async () => demo.again(Date.now());
  await show(ask, undefined, readAgain);
} catch (error) {
  console.error(error);
  document.getElementById("drive").hidden = true;
  document.getElementById("why").textContent =
    "The demo does not work in this browser, so this is only a picture of it.";
  fallback.hidden = false;
}
