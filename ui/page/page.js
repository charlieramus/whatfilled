// Everything on the page once a drive was read. `ask` takes a question for ui/bridge and gives the
// answer. Where it comes from is up to start.js: the window or the demo.

import { draw, light, nextBlock } from "./map.js";
import { report } from "./report.js";
import { count, date, dates, gaps, group, number, path, place, safe, size } from "./text.js";
import { bars, biggestOf, dayStarts, daysIn, last, moved, position, words } from "./time.js";

/** Lists start with this many lines, and the rest comes after a click. */
const LINES = 8;
/** The lists take longer than the map on a large drive, so they wait until the slider rests. */
const REST = 250;

const $ = (id) => document.getElementById(id);

function element(name, text, className) {
  const made = document.createElement(name);
  if (text !== undefined) made.textContent = text;
  if (className) made.className = className;
  return made;
}

function button(text, click) {
  const made = element("button", text);
  made.type = "button";
  made.addEventListener("click", click);
  return made;
}

/** `reveal` selects a file in Explorer. The demo has none. */
export async function show(ask, reveal) {
  const drive = await ask({ ask: "drive" });
  const { now, letter } = drive;
  let period = last(7 * 24, now);
  let days = [];
  /** The biggest day of the period, or null if there is none or it is not known yet. */
  let biggest = null;
  /** After a click on the biggest day: the period from before, and its biggest day. */
  let before = null;
  /** The last answer with the two lists, and the period that it is for. */
  let answered = null;
  /** What the map shows: the folders from the drive down to this one. */
  let trail = [{ item: "drive", name: `${letter}:` }];
  let map = null;
  let drawn = [];
  let lit = null;
  let chosen = null;
  /** The block that the details are about: the chosen one, or 0 for the folder that fills the map. */
  let told = null;

  /** For everything that starts with a click or a key. */
  const run = (what) =>
    what().catch((error) => {
      $("error").textContent = `That did not work: ${error.message ?? error}`;
      $("error").hidden = false;
    });

  // The period

  function showPeriod() {
    const from = position(period.from, days, now);
    const until = position(period.until, days, now);
    const start = words({ from: period.from, until: null }, now);
    const end = period.until === null ? "until now" : words(period, now);
    for (const [handle, at, text] of [
      ["from", from, start],
      ["until", until, end],
    ]) {
      $(handle).max = days.length;
      $(handle).value = Math.round(at);
      $(handle).setAttribute("aria-valuetext", text);
    }
    // The one that can still move has to be on top if both are in the same place.
    $("from").style.zIndex = from > days.length / 2 ? 3 : 2;
    $("chosen").style.left = `${(100 * from) / days.length}%`;
    $("chosen").style.right = `${100 - (100 * until) / days.length}%`;
    for (const bar of $("bars").children) {
      const { first, end } = bar.dataset;
      bar.classList.toggle("inside", Number(end) > from && Number(first) < until);
    }
    for (const length of $("lengths").children) {
      length.setAttribute("aria-pressed", String(Number(length.value) === period.hours));
    }
  }

  async function showDays() {
    days = dayStarts(now, Number($("span").value));
    const timeline = await ask({ ask: "timeline", days });
    const all = bars(timeline.days, Math.floor($("bars").clientWidth / 4));
    const highest = Math.max(1, ...all.map((bar) => bar.bytes));
    $("bars").replaceChildren(
      ...all.map(({ first, end, bytes }) => {
        const bar = element("i");
        bar.style.height = `${(100 * bytes) / highest}%`;
        bar.style.flexGrow = end - first;
        Object.assign(bar.dataset, { first, end });
        const time = { from: days[first], until: days[end] ?? now };
        bar.title = `${size(bytes)} arrived ${words(time, now)}`;
        return bar;
      }),
    );
    const { one } = dates(0, now);
    const marks = [0, 1, 2].map((third) => one(days[Math.round((third * days.length) / 3)]));
    $("axis").replaceChildren(...[...marks, "now"].map((text) => element("span", text)));
    const { files, bytes } = timeline.earlier;
    const earlier = `${size(bytes)} in ${count(files, "file")} arrived before ${marks[0]}. `;
    $("earlier").textContent = files > 0 ? earlier : "";
    showPeriod();
  }

  /** The whole answer about what arrived, as one sentence. */
  function headline({ files, bytes }, about) {
    const what = files > 0 ? `${size(bytes)} arrived` : "Nothing arrived";
    return `${what} ${words(about, now)}`;
  }

  /** The line under the answer. It is always the same button, so that it keeps the focus. */
  function showBiggest() {
    let text = "";
    if (before) {
      text = `Back to what arrived ${words(before.period, now)}`;
    } else if (biggest) {
      const day = date(biggest.day.from, new Date(now).getFullYear(), false);
      text = `The biggest day was ${day}: ${size(biggest.bytes)}.`;
    }
    $("biggest").textContent = text;
    $("biggest").title = biggest && !before ? "Show only this day" : "";
  }

  async function findBiggest({ from, until }) {
    const starts = daysIn({ from, until }, now);
    if (starts.length === 0) return null;
    // The last day that is asked for goes on until now, so one more ends the period.
    const asked = until === null ? starts : [...starts, until];
    const timeline = await ask({ ask: "timeline", days: asked });
    return biggestOf(starts, timeline.days.slice(0, starts.length), until);
  }

  /** If the slider starts later than this day, it gets the shortest length that has the day. */
  function reach(day) {
    if (day.from >= days[0]) return;
    const lengths = [...$("span").options].map((option) => option.value);
    const enough = lengths.find((many) => dayStarts(now, Number(many))[0] <= day.from);
    $("span").value = enough ?? lengths.at(-1);
    run(showDays);
  }

  let resting = 0;
  /** `known` is the biggest day of the new period, if it was found before. */
  function setPeriod(next, known = null, back = null) {
    period = next;
    biggest = known;
    before = back;
    showBiggest();
    showPeriod();
    run(showLight);
    $("lists").setAttribute("aria-busy", "true");
    clearTimeout(resting);
    resting = setTimeout(() => run(showLists), REST);
  }

  // The map

  async function showMap() {
    const width = $("map").clientWidth;
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
    const height = Math.round(Math.max(22 * rem, Math.min(30 * rem, width * 0.38)));
    const folder = trail.at(-1).item;
    map = await ask({ ask: "map", folder, width, height, title: 1.25 * rem, edge: 3 });
    chosen = told = null;
    $("mark").hidden = true;
    $("map").style.height = `${height}px`;
    drawn = draw($("blocks"), map);
    showTrail();
    $("details").replaceChildren(element("p", $("help").textContent, "quiet"));
    await showLight();
    if (trail.length > 1) await tell(0);
  }

  /** One at a time: while the slider moves, only the newest period is asked for next. */
  let busy = false;
  let again = false;
  async function showLight() {
    again = true;
    if (busy || !map) return;
    busy = true;
    try {
      while (again) {
        again = false;
        const [asked, wanted] = [map, period];
        const { from, until } = wanted;
        let answer = null;
        try {
          answer = await ask({ ask: "light", map: asked.map, from, until });
        } catch (error) {
          // Fine if there is a new map now.
          if (asked === map) throw error;
        }
        if (asked !== map) {
          again = true;
          continue;
        }
        lit = answer;
        light(drawn, map, lit);
        const { files } = lit.total;
        $("answer").textContent = headline(lit.total, wanted);
        $("files").textContent = files > 0 ? `On ${letter}:, in ${count(files, "file")}.` : "";
        showArrivedInChosen();
      }
    } finally {
      busy = false;
    }
  }

  function showTrail() {
    const steps = trail.map(({ name }, at) => {
      const step = element("li");
      if (at < trail.length - 1) {
        step.append(button(name, () => run(() => leaveTo(at))));
      } else {
        const here = element("span", name);
        here.setAttribute("aria-current", "location");
        step.append(here);
      }
      return step;
    });
    $("trail").replaceChildren(...steps);
  }

  async function leaveTo(at) {
    trail = trail.slice(0, at + 1);
    await showMap();
    $("map").focus({ preventScroll: true });
  }

  /** Makes a folder fill the map. */
  async function enter(at) {
    const info = await ask({ ask: "details", item: map.blocks[at].item });
    const parts = (info.paths[0] ?? "").split("\\");
    const steps = [];
    for (let block = at; block; block = map.blocks[block].inside) {
      const { item, name } = map.blocks[block];
      const text = group(item) ?? name ?? parts.at(-1 - steps.length) ?? "";
      steps.unshift({ item, name: safe(text) });
    }
    trail = [...trail, ...steps];
    await showMap();
    $("map").focus({ preventScroll: true });
  }

  // The chosen block

  const canEnter = ({ item, is_folder: isFolder, files }) => item !== null && isFolder && files > 0;

  function showArrivedInChosen() {
    const line = $("arrived-in");
    if (!line) return;
    const bytes = lit.arrived[told];
    let text = `${bytes > 0 ? size(bytes) : "Nothing"} arrived ${words(period, now)}`;
    if (lit.may_have_grown.includes(told)) {
      const { is_folder: isFolder, item } = map.blocks[told];
      const isFile = !isFolder && item !== null;
      text += isFile ? ". It may have grown" : ". A large file in it may have grown";
    }
    line.textContent = `${text}.`;
  }

  async function choose(at) {
    chosen = at;
    const { left, top, width, height } = drawn[at].outside.style;
    Object.assign($("mark").style, { left, top, width, height });
    $("mark").hidden = false;
    await tell(at);
  }

  async function tell(at) {
    told = at;
    const [block, asked] = [map.blocks[at], map];
    const info = block.item === null ? null : await ask({ ask: "details", item: block.item });
    if (asked !== map || told !== at) return;

    let title = "Many small files and folders together";
    if (info?.paths.length) title = info.paths.map((text) => path(letter, text)).join(" and ");
    else if (info) title = group(info.item) ?? `${letter}:`;

    const { files, bytes } = info ?? block;
    let facts = `${size(bytes)} in ${count(files, "file")}`;
    if (info && !info.is_folder) {
      const { one } = dates(0, now);
      facts = `${size(bytes)}, arrived ${one(info.arrived)}, last changed ${one(info.modified)}`;
    }
    const arrived = element("p");
    arrived.id = "arrived-in";
    const texts = element("div");
    texts.append(element("p", title, "title"));
    if (info?.label) texts.append(element("p", info.label, "quiet"));
    texts.append(element("p", facts), arrived);
    const actions = element("div", undefined, "actions");
    $("details").replaceChildren(texts, actions);
    if (at > 0 && canEnter(block)) {
      actions.append(button("Go into this folder", () => run(() => enter(at))));
    } else if (block.inside > 0) {
      actions.append(button("Go into its folder", () => run(() => enter(block.inside))));
    }
    if (reveal && Number.isInteger(block.item)) {
      const problem = element("p");
      texts.append(problem);
      const say = (error) => (problem.textContent = safe(String(error)));
      actions.append(button("Show in Explorer", () => reveal(block.item).then(() => say(""), say)));
    }
    showArrivedInChosen();
  }

  $("map").addEventListener("click", (event) => {
    const at = Number(event.target.closest(".block")?.dataset.at);
    // The second half of a double click would go into a folder of the new map.
    if (!at || event.detail > 1) return;
    run(() => (canEnter(map.blocks[at]) ? enter(at) : choose(at)));
  });
  $("map").addEventListener("dblclick", (event) => {
    const at = Number(event.target.closest(".block")?.dataset.at);
    if (at && at === chosen && map.blocks[at].inside > 0) run(() => enter(map.blocks[at].inside));
  });

  /** What a key does on the map, or nothing. */
  function keyOnMap(key) {
    const firstIn = (folder) => map.blocks.findIndex((block) => block.inside === folder);
    if (key.startsWith("Arrow")) {
      const next = chosen === null ? firstIn(0) : nextBlock(map.blocks, chosen, key);
      return () => (next > 0 ? choose(next) : Promise.resolve());
    }
    if (key === "Enter" && chosen !== null) {
      const [inside, at] = [firstIn(chosen), chosen];
      if (inside > 0) return () => choose(inside);
      if (canEnter(map.blocks[at])) return () => enter(at);
    }
    if (key === "Escape") {
      const outside = chosen === null ? 0 : map.blocks[chosen].inside;
      if (outside) return () => choose(outside);
      if (trail.length > 1) return () => leaveTo(trail.length - 2);
    }
    return null;
  }
  $("map").addEventListener("keydown", (event) => {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    const what = keyOnMap(event.key);
    if (!what) return;
    event.preventDefault();
    run(what);
  });

  // The two answers

  function fill(list, lines, rest) {
    const rows = lines.map(([bytes, where, label, when]) => {
      const row = element("li");
      const what = element("div");
      what.append(element("p", where));
      // What a well-known file or folder is.
      if (label) what.append(element("p", label, "quiet"));
      row.append(element("b", size(bytes)), what, element("small", when));
      return row;
    });
    if (rest) rows.push(element("li", rest, "quiet"));
    const hidden = lines.length > LINES ? rows.slice(LINES) : [];
    for (const row of hidden) row.hidden = true;
    list.replaceChildren(...rows);
    const more = list.nextElementSibling;
    more.hidden = hidden.length === 0;
    more.textContent = `Show ${number(lines.length - LINES)} more`;
    more.onclick = () => {
      for (const row of hidden) row.hidden = false;
      more.hidden = true;
      hidden[0].tabIndex = -1;
      hidden[0].focus();
    };
  }

  async function showLists() {
    const asked = period;
    const [lists, found] = await Promise.all([
      ask({ ask: "lists", from: asked.from, until: asked.until }),
      findBiggest(asked),
    ]);
    if (asked !== period) return;
    biggest = found;
    showBiggest();
    answered = { lists, period: asked };
    fillBox();
    const { arrived, may_have_grown: grown } = lists;
    const { one, range } = dates(asked.from, now);

    const { files, bytes } = arrived.total;
    const total = `${size(bytes)} in ${count(files, "file")}`;
    $("arrived-total").textContent = files > 0 ? total : "nothing";
    const others = `${size(arrived.others.bytes)} in ${count(arrived.other_places, "other place")}`;
    fill(
      $("arrived"),
      arrived.places.map((entry) => [
        entry.bytes,
        place(entry, letter),
        entry.label,
        range(entry.mostly),
      ]),
      arrived.other_places > 0 ? others : "",
    );

    const many = grown.files.length + grown.others;
    const large = many > 0 ? count(many, "large file") : "no large files";
    const when = asked.until === null ? "since" : "in this period";
    $("grown-total").textContent = many > 0 ? `${large}, there before and changed ${when}` : large;
    fill(
      $("grown"),
      grown.files.map((file) => [
        file.bytes,
        path(letter, file.path),
        file.label,
        one(file.modified),
      ]),
      grown.others > 0 ? `and ${number(grown.others)} more` : "",
    );
    $("past").hidden = asked.until === null;
    $("also").textContent = many > 0 ? `Separately, ${large} may have grown.` : "";

    const missing = gaps(lists);
    $("gaps").hidden = missing.length === 0;
    $("gap-list").replaceChildren(...missing.map((text) => element("li", text)));
    $("lists").removeAttribute("aria-busy");
    // Not what is on the page, because the map can still be on its way to this period.
    $("spoken").textContent = `${headline(arrived.total, asked)}. ${$("also").textContent}`;
  }

  // The answer as text

  /** Once there is an answer for the period. Until then, the box is open and empty. */
  function fillBox() {
    if (!$("box").open || answered?.period !== period) return;
    $("text").value = report(answered.lists, letter, period, now);
    $("text").setSelectionRange(0, 0);
    $("text").scrollTop = 0;
    $("text").readOnly = false;
    $("copy").disabled = false;
  }

  $("as-text").addEventListener("click", () => {
    $("box").showModal();
    fillBox();
  });
  $("copy").addEventListener("click", async () => {
    $("copied").textContent = "";
    try {
      await navigator.clipboard.writeText($("text").value);
      $("copied").textContent = "Copied.";
    } catch {
      // Such as in another page that doesn't allow it.
      $("text").focus();
      $("text").select();
      $("copied").textContent = "The browser did not allow this. The text is selected, so press Ctrl+C.";
    }
  });
  $("text").addEventListener("input", () => ($("copied").textContent = ""));
  $("close").addEventListener("click", () => $("box").close());
  // Also after Escape. The text is forgotten.
  $("box").addEventListener("close", () => {
    $("text").value = $("copied").textContent = "";
    $("text").readOnly = $("copy").disabled = true;
    $("as-text").focus();
  });

  // Everything else

  for (const handle of ["from", "until"]) {
    $(handle).addEventListener("input", (event) => {
      setPeriod(moved(period, handle, Number(event.target.value), days, now));
    });
  }
  $("bars").addEventListener("click", (event) => {
    const { first, end } = event.target.dataset;
    if (first) setPeriod({ from: days[first], until: days[end] ?? null });
  });
  $("biggest").addEventListener("click", () => {
    if (before) return setPeriod(before.period, before.biggest);
    const { day } = biggest;
    reach(day);
    setPeriod(day, null, { period, biggest });
  });
  for (const length of $("lengths").children) {
    length.addEventListener("click", () => setPeriod(last(Number(length.value), now)));
  }
  $("span").addEventListener("change", () => run(showDays));

  $("drive").hidden = false;
  const { files, bytes } = drive.total;
  $("size").textContent = `${letter}: has ${size(bytes)} in ${count(files, "file")}.`;
  await showDays();
  await showMap();
  await showLists();

  async function fitAgain() {
    const item = map.blocks[chosen]?.item;
    await showDays();
    await showMap();
    const same = map.blocks.findIndex((block) => block.item === item);
    if (item && same > 0) await choose(same);
  }
  let width = $("map").clientWidth;
  let resized = 0;
  new ResizeObserver(() => {
    if ($("map").clientWidth === width) return;
    width = $("map").clientWidth;
    clearTimeout(resized);
    resized = setTimeout(() => run(fitAgain), 150);
  }).observe($("map"));
}
