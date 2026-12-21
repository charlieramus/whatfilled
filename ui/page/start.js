// The window: choosing a drive, and waiting until it is read. The demo has its own start.js.

import { show } from "./page.js";
import { safe, space as words } from "./text.js";

const { invoke } = window.__TAURI__.core;

const start = document.createElement("section");
start.id = "start";
document.getElementById("drive").before(start);

function element(name, text) {
  const made = document.createElement(name);
  if (text !== undefined) made.textContent = safe(text);
  return made;
}

function button(text, click) {
  const made = element("button", text);
  made.type = "button";
  made.addEventListener("click", click);
  return made;
}

async function chooseDrive(problem) {
  const list = element("ul");
  start.replaceChildren(
    element("h2", "What arrived on your drive?"),
    element("p", "WhatFilled reads the index of files that Windows keeps. It never changes your files."),
    list,
    element("p", "Windows then asks for admin rights, which reading the index needs. It says “Unknown publisher”, because WhatFilled is not signed. Check that the program is whatfilled-helper.exe."),
  );
  if (problem) {
    const note = element("p", problem);
    note.setAttribute("role", "alert");
    start.firstChild.after(note);
  }
  for (const { letter, problem, space } of await invoke("drives")) {
    const row = element("li");
    const read = button(`Read ${letter}:`, () => invoke("read", { letter }).then(wait));
    read.disabled = problem !== null;
    row.append(read);
    const beside = problem ?? (space && words(space));
    if (beside) {
      const text = element("span", beside);
      text.id = `about-${letter}`;
      read.setAttribute("aria-describedby", text.id);
      row.append(text);
    }
    list.append(row);
  }
  list.querySelector("button:enabled")?.focus();
}

const STEPS = {
  starting: "Starting",
  prompt: "Waiting for your answer to Windows' question",
  reading: "Reading the index",
  receiving: "Receiving the list",
  preparing: "Sorting it",
};

/** Shows how far it is, until there is something else to show. */
async function wait() {
  const title = element("h2");
  const step = element("p");
  step.setAttribute("role", "status");
  const bar = element("progress");
  bar.setAttribute("aria-labelledby", "step");
  step.id = "step";
  const cancel = button("Cancel", () => {
    cancel.disabled = true;
    invoke("cancel");
  });
  start.replaceChildren(title, step, bar, cancel);

  for (;;) {
    const now = await invoke("state");
    if (now.state === "ready") return ready();
    if (now.state !== "busy") return chooseDrive(now.why);
    title.textContent = now.again ? `Reading ${now.letter}: again, to compare` : `Reading ${now.letter}:`;
    // Only if it changes, so that a screen reader says each step once.
    const text = STEPS[now.step];
    if (step.textContent !== text) step.textContent = text;
    if (now.total > 0) {
      bar.max = now.total;
      bar.value = now.done;
    } else bar.removeAttribute("value");
    cancel.hidden = now.step !== "reading" && now.step !== "receiving";
    await new Promise((done) => setTimeout(done, 100));
  }
}

async function ready() {
  start.hidden = true;
  const back = button("Back to the start", async () => {
    await invoke("forget");
    location.reload();
  });
  document.querySelector("header").append(back);
  // The page of the second reading comes after the reload, and this one never goes on.
  const readAgain = async () => {
    await invoke("again");
    location.reload();
    await new Promise(() => {});
  };
  await show(
    async (question) => {
      const { ok, error } = JSON.parse(await invoke("ask", { question: JSON.stringify(question) }));
      if (error) throw new Error(error);
      return ok;
    },
    (item) => invoke("show", { item }),
    readAgain,
  );
}

// After a reload, it goes on where it was.
const { state } = await invoke("state");
await (state === "idle" ? chooseDrive() : wait());
