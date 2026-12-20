// Everything on the page once a drive was read. `ask` takes a question for ui/bridge and gives the
// answer. Where it comes from is up to start.js: the window or the demo.

import { draw, light, nextBlock } from "./map.js";
import { report } from "./report.js";
import {
  count,
  date,
  dates,
  filesOf,
  gaps,
  group,
  number,
  path,
  place,
  safe,
  size,
  space as spaceWords,
} from "./text.js";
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
  // Most of these put something else in their place, and the second half of a double click would
  // press that.
  made.addEventListener("click", (event) => event.detail > 1 || click());
  return made;
}

/** `reveal` selects a file in Explorer. The demo has none. */
export async function show(ask, reveal) {
  const drive = await ask({ ask: "drive" });
  const { now, letter, space } = drive;
  let period = last(7 * 24, now);
  let days = [];
  /** The biggest day of the period, or null if there is none or it is not known yet. */
  let biggest = null;
  /** After a click on the biggest day: the period from before, and its biggest day. */
  let before = null;
  /** The last answer with the two lists, and the period that it is for. */
  let answered = null;
  /** What the list of what arrived shows: `folders` or `files`. Both are all of the same total. */
  let view = "folders";
  /** What the map shows: the folders from the drive down to this one. */
  let trail = [{ item: "drive", name: `${letter}:` }];
  let map = null;
  let drawn = [];
  /** The last light of the map, and the kind that it is for. */
  let lit = null;
  /** Only files of this kind are lit on the map. Null for all of them. Nothing else on the page goes
   * by it: the answer, the lists and the text stay about everything. */
  let kind = null;
  let chosen = null;
  /** The block that the details are about: the chosen one, or 0 for the folder that fills the map. */
  let told = null;
  /** The file that the details are about if it is too small for a block, and its light. */
  let alone = null;
  let aloneLit = null;
  /** What kind of file the details are about, or undefined if it is not one file. */
  let toldKind;
  /** What is chosen again when the map is drawn again. `isHere` is true for a file in the folder that
   * fills the map, which is chosen even if it has no block. */
  let wanted = null;
  /** The line of a list that led to this map, and where it was on the screen. */
  let cameFrom = null;
  /** Both count up, so that only the newest click and the newest map go on. */
  let clicks = 0;
  let maps = 0;
  /** The number of the map that is on the page. Another one is on its way if `maps` is higher. */
  let shown = 0;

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

  /** Where that is, and how full the drive is now. "which has" keeps the two apart: the free space is
   * not a result of what arrived. */
  function about({ files }) {
    const where = `In ${count(files, "file")} on ${letter}:`;
    if (!space) return files > 0 ? `${where}.` : "";
    const full = spaceWords(space);
    return files > 0 ? `${where}, which has ${full}.` : `${letter}: has ${full}.`;
  }

  /** The line under that. It is always the same button, so that it keeps the focus. */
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
    const asked = (maps += 1);
    const answer = await ask({ ask: "map", folder, width, height, title: 1.25 * rem, edge: 3 });
    if (asked !== maps) return;
    map = answer;
    shown = asked;
    chosen = told = alone = null;
    $("mark").hidden = true;
    $("map").style.height = `${height}px`;
    drawn = draw($("blocks"), map);
    showTrail();
    $("details").replaceChildren(element("p", $("help").textContent, "quiet"));
    await showLight();
    if (asked !== maps) return;
    const at = wanted ? blockOf(wanted) : null;
    if (at !== null) await choose(at, wanted.item);
    else if (trail.length > 1) await tell(0);
  }

  /** The block to mark for a file or folder: its own, or the one for many small files. 0 if there is
   * none for a file in this folder, such as an empty one, and null if it is somewhere else. */
  function blockOf({ item, isHere }) {
    const own = map.blocks.findIndex((block) => block.item === item);
    if (own > 0) return own;
    const isSmall = (block) => block.inside === 0 && block.item === null;
    return isHere ? Math.max(0, map.blocks.findIndex(isSmall)) : null;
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
        const [asked, during, file, only] = [map, period, alone, kind];
        const { from, until } = during;
        let answer = null;
        try {
          answer = await ask({ ask: "light", map: asked.map, from, until, file, kind: only });
        } catch (error) {
          // Fine if there is a new map now, or one on its way, which then asks for its own light.
          if (asked === map && shown === maps) throw error;
        }
        if (asked !== map) again = true;
        if (asked !== map || !answer) continue;
        lit = { ...answer, kind: only };
        aloneLit = { of: file, ...lit.file };
        light(drawn, map, lit);
        $("answer").textContent = headline(lit.total, during);
        $("files").textContent = about(lit.total);
        showWhatIsLit(during);
        showArrivedInChosen();
      }
    } finally {
      busy = false;
    }
  }

  /** With a kind chosen: what that lights, for the line above the map and for a screen reader. */
  function onlyLit(kind, { files, bytes }, during) {
    const what = filesOf(kind);
    if (files === 0) return `Nothing is lit, because no ${what} arrived ${words(during, now)}`;
    return `Only ${what} that arrived are lit: ${size(bytes)} on ${letter}:`;
  }

  /** What orange means on the map, above it. */
  function showWhatIsLit(during) {
    $("lit").textContent = lit.kind ? onlyLit(lit.kind, lit.of_kind.total, during) : "Arrived";
    $("all").hidden = lit.kind === null;
    $("shown").classList.toggle("only", lit.kind !== null);
  }

  function pressKind() {
    for (const row of $("kinds").querySelectorAll("button")) {
      row.setAttribute("aria-pressed", String(row.value === kind));
    }
  }

  function setKind(next) {
    kind = next;
    pressKind();
    // Only here, because the line above the map changes with every step of the slider.
    const only = kind && `Only ${filesOf(kind)} that arrived are lit on the map.`;
    $("spoken").textContent = only ?? "Everything that arrived is lit on the map.";
    run(showLight);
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

  /** Makes the last of these folders fill the map. */
  async function goTo(folders) {
    trail = folders;
    await showMap();
    $("map").focus({ preventScroll: true });
  }

  function leaveTo(at) {
    clicks += 1;
    wanted = cameFrom = null;
    return goTo(trail.slice(0, at + 1));
  }

  /** Shows something on the map: a folder fills it, and a file is chosen in its folder. `line` is the
   * one of the lists that was clicked. */
  async function showOnMap(item, line = null) {
    const asked = (clicks += 1);
    const info = await ask({ ask: "details", item });
    if (asked !== clicks) return;
    wanted = info.is_folder ? null : { item, isHere: true };
    cameFrom = line && { line, top: line.getBoundingClientRect().top };
    const itself = { item, name: info.paths[0]?.split("\\").at(-1) };
    const folders = info.is_folder ? [...info.folders, itself] : info.folders;
    await goTo(
      folders.map(({ item, name }) => ({ item, name: group(item) ?? safe(name ?? `${letter}:`) })),
    );
    if (line && asked === clicks) scrollToMap();
  }

  const enter = (at) => showOnMap(map.blocks[at].item);

  /** Only if a part of it can't be seen. This scrolls the page itself and nothing around it, so that
   * another page with the demo in it stays where it is. */
  function scrollToMap() {
    const { top, bottom } = $("map").parentElement.getBoundingClientRect();
    if (top < 0 || bottom > innerHeight) scrollBy(0, top - 8);
  }

  function backToList() {
    const { line, top } = cameFrom;
    line.focus({ preventScroll: true });
    scrollBy(0, line.getBoundingClientRect().top - top);
  }

  /** When the line is gone, there is no way back to it. */
  function forgetLine() {
    cameFrom = null;
    const back = $("back");
    if (!back) return;
    if (document.activeElement === back) $("map").focus({ preventScroll: true });
    back.remove();
  }

  // The chosen block

  const canEnter = ({ item, is_folder: isFolder, files }) => item !== null && isFolder && files > 0;

  function showArrivedInChosen() {
    const line = $("arrived-in");
    // The light of a file without a block comes a moment later.
    if (!line || (alone !== null && aloneLit.of !== alone)) return;
    const { is_folder: isFolder, item } = map.blocks[told];
    const isFile = alone !== null || (!isFolder && item !== null);
    const bytes = alone === null ? lit.arrived[told] : aloneLit.arrived.bytes;
    const isNew = alone === null ? bytes > 0 : aloneLit.arrived.files > 0;
    const hasGrown = alone === null ? lit.may_have_grown.includes(told) : aloneLit.may_have_grown;
    let text = `${isNew ? size(bytes) : "Nothing"} arrived ${words(period, now)}`;
    if (lit.kind && isNew) {
      const of = lit.of_kind.arrived[told];
      const what = filesOf(lit.kind);
      const part = of === bytes ? "all" : of > 0 ? size(of) : "none";
      if (!isFile) text += `, ${part} of it ${what}`;
      else if (toldKind !== lit.kind) text += `. It is not lit, because only ${what} are`;
    }
    if (hasGrown) text += isFile ? ". It may have grown" : ". A large file in it may have grown";
    line.textContent = `${text}.`;
  }

  /** `item` is a file without a block of its own if it is not what the block is. */
  async function choose(at, item = map.blocks[at].item) {
    const block = map.blocks[at];
    const isFile = item !== block.item || !block.is_folder;
    wanted = item === null ? null : { item, isHere: isFile && !(block.inside > 0) };
    chosen = at || null;
    $("mark").hidden = at === 0;
    if (at > 0) {
      const { left, top, width, height } = drawn[at].outside.style;
      Object.assign($("mark").style, { left, top, width, height });
    }
    await tell(at, item);
  }

  async function tell(at, item = map.blocks[at].item) {
    const [block, asked] = [map.blocks[at], map];
    told = at;
    alone = item === block.item ? null : item;
    const isSame = () => asked === map && told === at && item === (alone ?? block.item);
    const info = item === null ? null : await ask({ ask: "details", item });
    if (!isSame()) return;
    toldKind = info?.kind;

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
    // Read out with the rest when something is chosen, but not at every step of the slider.
    arrived.setAttribute("aria-live", "off");
    const texts = element("div");
    texts.append(element("p", title, "title"));
    if (info?.label) texts.append(element("p", info.label, "quiet"));
    texts.append(element("p", facts), arrived);
    if (alone !== null) {
      const isMarked = "It is one of the many small files in the marked block.";
      const why = at > 0 ? isMarked : "It is too small to see on the map.";
      texts.append(element("p", why, "quiet"));
    }
    const actions = element("div", undefined, "actions");
    $("details").replaceChildren(texts, actions);
    if (at > 0 && canEnter(block)) {
      actions.append(button("Go into this folder", () => run(() => enter(at))));
    } else if (block.inside > 0) {
      actions.append(button("Go into its folder", () => run(() => enter(block.inside))));
    }
    if (reveal && Number.isInteger(item)) {
      const problem = element("p");
      texts.append(problem);
      const say = (error) => (problem.textContent = safe(String(error)));
      actions.append(button("Show in Explorer", () => reveal(item).then(() => say(""), say)));
    }
    if (cameFrom?.line.isConnected) {
      const back = button("Back to the list", backToList);
      back.id = "back";
      actions.append(back);
    }
    showArrivedInChosen();
    if (alone !== null) await showLight();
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
    const rows = lines.map(([bytes, where, label, when, item]) => {
      const row = element("li");
      const what = element("div");
      const line = button(where, () => run(() => showOnMap(item, line)));
      line.title = "Show on the map";
      what.append(line);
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

  /** What kind of files arrived: the same total as the list below, told in another way. */
  function fillKinds({ kinds, total }) {
    const focused = $("kinds").contains(document.activeElement) && document.activeElement.value;
    const rows = kinds.map(({ kind: name, bytes }) => {
      const row = button(undefined, () => {
        setKind(kind === name ? null : name);
        if (kind) scrollToMap();
      });
      row.value = name;
      row.title = "Light only these on the map";
      row.append(element("b", size(bytes)), " ", element("span", name));
      // A single one is all of it, and a full bar would say nothing.
      if (kinds.length > 1) {
        const share = element("i");
        // Never too small to see, as on the map.
        const width = bytes > 0 ? `max(2px, ${(100 * bytes) / total.bytes}%)` : "0";
        share.style.setProperty("--share", width);
        row.append(share);
      }
      return row;
    });
    const lines = rows.map((row) => {
      const line = element("li");
      line.append(row);
      return line;
    });
    $("kinds").replaceChildren(...lines);
    pressKind();
    rows.find((row) => row.value === focused)?.focus({ preventScroll: true });
    $("kinds").hidden = $("about-kinds").hidden = kinds.length === 0;
  }

  function fillArrived() {
    for (const choice of $("views").children) {
      choice.setAttribute("aria-pressed", String(choice.value === view));
    }
    if (!answered) return;
    const { arrived } = answered.lists;
    const { one, range } = dates(answered.period.from, now);
    const isFiles = view === "files";
    const lines = isFiles
      ? arrived.files.map((file) => [path(letter, file.path), one(file.arrived), file])
      : arrived.places.map((entry) => [place(entry, letter), range(entry.mostly), entry]);
    const { bytes } = isFiles ? arrived.other_files : arrived.others;
    const others = isFiles ? arrived.other_files.files : arrived.other_places;
    fill(
      $("arrived"),
      lines.map(([where, when, { bytes, label, item }]) => [bytes, where, label, when, item]),
      others > 0 ? `${size(bytes)} in ${count(others, isFiles ? "other file" : "other place")}` : "",
    );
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
    forgetLine();
    fillArrived();
    const { arrived, may_have_grown: grown } = lists;
    const { one } = dates(asked.from, now);

    const { files, bytes } = arrived.total;
    const total = `${size(bytes)} in ${count(files, "file")}`;
    $("arrived-total").textContent = files > 0 ? total : "nothing";
    fillKinds(arrived);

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
        file.item,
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
    const texts = [`${headline(arrived.total, asked)}.`, $("also").textContent];
    if (kind) {
      const amount = arrived.kinds.find((one) => one.kind === kind);
      texts.push(onlyLit(kind, amount ?? { files: 0, bytes: 0 }, asked));
    }
    $("spoken").textContent = texts.join(" ");
  }

  // The answer as text

  /** Once there is an answer for the period. Until then, the box is open and empty. */
  function fillBox() {
    if (!$("box").open || answered?.period !== period) return;
    $("text").value = report(answered.lists, letter, period, now, space);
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
  for (const choice of $("views").children) {
    choice.addEventListener("click", () => {
      if (view === choice.value) return;
      view = choice.value;
      // Before the old lines are gone, because one of them can be the way back.
      if ($("arrived").contains(cameFrom?.line)) forgetLine();
      fillArrived();
    });
  }
  $("all").addEventListener("click", () => {
    // Before the button is gone.
    $("map").focus({ preventScroll: true });
    setKind(null);
  });
  $("span").addEventListener("change", () => run(showDays));

  $("drive").hidden = false;
  const { files, bytes } = drive.total;
  $("size").textContent = `${letter}: has ${size(bytes)} in ${count(files, "file")}.`;
  await showDays();
  await showMap();
  await showLists();

  async function fitAgain() {
    await showDays();
    await showMap();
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
