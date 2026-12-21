// Everything on the page once a drive was read. `ask` takes a question for ui/bridge and gives the
// answer. Where it comes from is up to start.js: the window or the demo.

import { draw, light, markGone, nextBlock, stack, within } from "./map.js";
import { report } from "./report.js";
import {
  changed,
  count,
  date,
  dates,
  filesOf,
  gaps,
  group,
  moment,
  number,
  path,
  place,
  safe,
  size,
  spaceSince,
  space as spaceWords,
} from "./text.js";
import { bars, biggestOf, dayStarts, daysIn, last, moved, position, words } from "./time.js";

/** Lists start with this many lines, and the rest comes after a click. */
const LINES = 8;
/** The lists take longer than the map on a large drive, so they wait until the slider rests. */
const REST = 250;

/** Under the large line about the age. It must never sound like advice. */
const AGE_NOTE = "Counted from when a file arrived or last changed, whichever is later. Not from when it was last used.";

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

/** Under the large line about what was downloaded: why it is "at least". */
const MARK_NOTE = "Browsers and Windows mark files from the internet. Many programs, such as game launchers, set no mark, and it can be removed.";

/** The page as it was before `show`, to start again after a second reading. */
let fresh = null;

/** `reveal` selects a file in Explorer. The demo has none. `readAgain` reads the drive again, to
 * compare. When it is done, the page starts again with the new reading. */
export async function show(asked, reveal, readAgain) {
  fresh ??= { drive: $("drive").cloneNode(true), box: $("box").cloneNode(true) };
  /** After a second reading, this page is replaced, and nothing that it still has to do goes on. */
  let isOver = false;
  const ask = (question) => (isOver ? new Promise(() => {}) : asked(question));
  const drive = await ask({ ask: "drive" });
  const { now, letter, space, since } = drive;
  /** What changed since the first reading, if this is a second one. A third answer: never added to
   * the other two, and never on the page at the same time as they are. */
  const compared = since === null ? null : await ask({ ask: "compare" });
  const then = compared && moment(since, now);
  /** The line about what may have grown, while the page shows what arrived. */
  let alsoText = "";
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
  /** The last light of the map, with the kind and the tab that it is for. */
  let lit = null;
  /** Only files of this kind are lit on the map. Null for all of them. Nothing else on the page goes
   * by it: the answer, the lists and the text stay about everything. */
  let kind = null;
  /** How much on the drive has not changed for how long, once it is known: it stays the same until the
   * drive is read again. */
  let ages = null;
  /** The same as `kind` for these steps, by their number. */
  let step = null;
  /** Which files are marked as downloaded, once it is known. It stays the same, as `ages` does. */
  let downloads = null;
  let chosen = null;
  /** The block that the details are about: the chosen one, or 0 for the folder that fills the map. */
  let told = null;
  /** The file that the details are about if it is too small for a block, and its light. */
  let alone = null;
  let aloneLit = null;
  /** The answer about the file that the details are about. For anything else, it has no kind. */
  let toldInfo = null;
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
    // With no period, there is no such day. The empty line keeps its space.
    if (!tab.hasPeriod) {
      text = "";
    } else if (before) {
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
    $("gone-marks").replaceChildren();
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
        const [asked, showing, during] = [map, tab, { period, file: alone, kind, step }];
        let answer = null;
        try {
          answer = await ask({ ...showing.question(during), map: asked.map });
        } catch (error) {
          // Fine if there is a new map now, or one on its way, which then asks for its own light.
          if (asked === map && shown === maps) throw error;
        }
        if (asked !== map || showing !== tab) again = true;
        if (asked !== map || showing !== tab || !answer) continue;
        lit = { ...showing.lit(answer, during), tab: showing };
        aloneLit = { of: during.file, ...answer.file };
        (showing.paint ?? light)(drawn, map, lit);
        markGone($("gone-marks"), map, lit.gone ?? []);
        showing.key(during);
        showInChosen();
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

  /** What orange means on the map, above it. `only` if that is just one kind. */
  function showWhatIsLit(text, only = false) {
    $("lit").textContent = text;
    $("all").hidden = !only;
    $("shown").classList.toggle("only", only);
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
      folders.map(({ item, name, leads_on: leadsOn }) => ({
        item,
        name: group(item) ?? safe(name ?? `${letter}:`),
        leadsOn,
      })),
    );
    if (line && asked === clicks) scrollToMap();
  }

  const enter = (at) => showOnMap(map.blocks[at].item);

  /** To the folder above. Those that only lead to this one are one block with it on the map there, so
   * this goes on to the first that has more in it. The trail leads to each of them. */
  function leave() {
    const above = trail.slice(0, -1).findLastIndex(({ leadsOn }) => !leadsOn);
    return leaveTo(Math.max(0, above));
  }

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

  /** What changed in the chosen block or file since the first reading. Files are in the lists only if
   * they are among the largest, so a file without a block may have nothing to say. */
  function changedInChosen() {
    const block = map.blocks[told];
    const item = alone ?? block.item;
    const isFile = alone !== null || (!block.is_folder && item !== null);
    if (isFile) {
      const find = (part) => compared[part].files.find((file) => file.item === item);
      if (find("new")) return `It is new since ${then}.`;
      if (find("grew")) return `It grew by ${size(find("grew").bytes)} since ${then}.`;
      if (find("shrank")) return `It shrank by ${size(find("shrank").bytes)} since ${then}.`;
      if (alone !== null) return "";
    }
    const [bytes, lost] = [lit.arrived[told], within(map.blocks, lit.gone, told)];
    const text = bytes > 0 ? `${size(bytes)} new or grown since ${then}.` : `Nothing new or grown since ${then}.`;
    return lost > 0 ? `${text} ${size(lost)} gone from it.` : text;
  }

  /** The line in the details that belongs to the tab. */
  function showInChosen() {
    const line = $("arrived-in");
    // The light of another tab, or of a file without a block, comes a moment later.
    if (!line || lit?.tab !== tab || (alone !== null && aloneLit.of !== alone)) return;
    line.textContent = tab.inChosen();
  }

  function arrivedInChosen() {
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
      else if (toldInfo.kind !== lit.kind) text += `. It is not lit, because only ${what} are`;
    }
    if (hasGrown) text += isFile ? ". It may have grown" : ". A large file in it may have grown";
    return `${text}.`;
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
    toldInfo = info;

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
    showInChosen();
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
      if (trail.length > 1) return leave;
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

  function fill(list, lines, rest, title = "Show on the map") {
    const rows = lines.map(([bytes, where, label, when, item]) => {
      const row = element("li");
      const what = element("div");
      // Nothing to show if not even the top folder is known.
      const line = item === null ? element("span", where) : button(where, () => run(() => showOnMap(item, line)));
      if (item !== null) line.title = title;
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
    alsoText = many > 0 ? `Separately, ${large} may have grown.` : "";

    const missing = gaps(lists);
    $("gaps").hidden = missing.length === 0;
    $("gap-list").replaceChildren(...missing.map((text) => element("li", text)));
    $("lists").removeAttribute("aria-busy");
    // Nothing in the other tabs goes by the period.
    if (!tab.hasPeriod) return;
    tab.top();
    speak();
  }

  // The answer as text

  /** Once there is an answer for the period. Until then, the box is open and empty. */
  function fillBox() {
    if (!$("box").open || answered?.period !== period) return;
    $("text").value = report(answered.lists, letter, period, now, space, compared);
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

  // What changed since the first reading

  /** The large line. New and grown are together, and what is gone is never subtracted. */
  function changedHeadline() {
    const what = changed(compared, false);
    if (what) return `Since ${then}: ${what}`;
    if (compared.shrank.total.files > 0) return `Since ${then}: nothing new, grown or gone`;
    return `Nothing changed since ${then}.`;
  }

  /** How full the drive is now, and how that changed. The files and the free space don't match
   * exactly, and LIMITS.md says why, so the page doesn't compare them. */
  function changedSpace() {
    const after = compared.space[1];
    if (!after) return "";
    const difference = spaceSince(compared.space, then);
    return `${letter}: has ${spaceWords(after)}${difference && `, ${difference}`}.`;
  }

  function shrankLine() {
    const { files, bytes } = compared.shrank.total;
    return files > 0 ? `Separately, ${count(files, "file")} shrank by ${size(bytes)} in all.` : "";
  }

  function fillChanges() {
    const amount = ({ files, bytes }) => (files > 0 ? `${size(bytes)} in ${count(files, "file")}` : "nothing");
    const rest = ({ files, bytes }) => (files > 0 ? `${size(bytes)} in ${count(files, "other file")}` : "");
    for (const part of ["new", "grew", "shrank"]) {
      const { total, files, others } = compared[part];
      $(`${part}-total`).textContent = amount(total);
      const when = (file) => (part === "new" ? "" : `now ${size(file.size)}`);
      const lines = files.map((file) => [file.bytes, path(letter, file.path), file.label, when(file), file.item]);
      fill($(part), lines, rest(others));
    }
    const { total, files, other_files: otherFiles, folders, others } = compared.gone;
    $("gone-total").textContent = amount(total);
    $("gone-folders").hidden = total.files === 0;
    // Without any file that is known by name, there is only one list.
    $("gone-named").hidden = $("same-total").hidden = files.length === 0;
    // What is gone is not on the map, but its folder is, or the nearest one that is still there.
    const title = "Show the folder on the map";
    const named = files.map((file) => [file.bytes, path(letter, file.path), file.label, "", file.folder]);
    fill($("gone-files"), named, rest(otherFiles), title);
    const where = (folder) => (folder.item === null ? group("unknown") : path(letter, folder.path));
    const lines = folders.map((folder) => [folder.bytes, where(folder), folder.label, count(folder.files, "file"), folder.item]);
    fill($("gone"), lines, rest(others), title);
    const { unknown } = compared;
    $("unknown").hidden = unknown === 0;
    $("unknown").textContent = `${count(unknown, "file")} could not be read in one of the two readings, and are in none of these.`;
  }

  // For how long nothing changed

  /** The large line, and how many files that is: the oldest step that has something in it, and so all
   * that is at least that old. */
  function oldest() {
    const limits = ["30 days", "6 months", "1 year", "2 years"];
    const at = ages.slice(0, 5).findLastIndex(({ files }) => files > 0);
    if (at < 1) return { text: "Nothing is known to be unchanged for more than 30 days", files: 0 };
    const { files, bytes } = ages[at];
    return { text: `${size(bytes)} has not changed for more than ${limits[at - 1]}`, files };
  }

  function setStep(next) {
    step = next;
    pressStep();
    const { age } = ages[step] ?? {};
    const only = age === "unknown" ? "what has no known age" : `what has not changed for ${age}`;
    $("spoken").textContent = age ? `Only ${only} is lit on the map.` : "Everything is lit on the map.";
    run(showLight);
  }

  function pressStep() {
    for (const row of $("age-key").querySelectorAll("button")) {
      row.setAttribute("aria-pressed", String(Number(row.value) === step));
    }
  }

  /** The key is the way to light one step too. */
  function fillAges() {
    const rows = ages.map(({ age, files, bytes }, at) => {
      const row = button(undefined, () => setStep(step === at ? null : at));
      row.value = at;
      row.title = "Light only this on the map";
      row.disabled = files === 0;
      const colour = element("i", undefined, "key");
      colour.style.background = `var(--step-${at})`;
      row.append(colour, element("span", age), " ", element("b", files > 0 ? size(bytes) : "nothing"));
      return row;
    });
    $("age-key").replaceChildren(...rows);
    pressStep();
  }

  function ageInChosen() {
    const block = map.blocks[told];
    if (alone !== null || (!block.is_folder && block.item !== null)) {
      const { age, arrived, modified } = toldInfo;
      if (age === "unknown") return "For how long it has not changed is unknown: a date is missing or in the future.";
      return `Not changed for ${age}, since ${arrived >= modified ? "it arrived" : "its last change"}.`;
    }
    // The oldest first, as the large line, and without what is not there.
    const parts = lit.parts[told].flatMap((bytes, at) => (bytes > 0 ? [[ages[at].age, bytes]] : []));
    const unknown = parts.at(-1)?.[0] === "unknown" ? parts.pop() : null;
    const texts = parts.reverse().map(([age, bytes], at) => `${size(bytes)} ${at === 0 ? "not changed " : ""}for ${age}`);
    if (unknown) texts.push(`${size(unknown[1])} unknown`);
    return texts.length > 0 ? `${texts.join(", ")}.` : "";
  }

  // What is marked as downloaded

  function downloadedHeadline() {
    const { files, bytes } = downloads.total;
    return files > 0 ? `At least ${size(bytes)} is marked as downloaded` : "Nothing is marked as downloaded";
  }

  function fillDownloads() {
    const { files, other_files: others } = downloads;
    const { one } = dates(0, now);
    const lines = files.map((file) => [file.bytes, path(letter, file.path), file.label, one(file.arrived), file.item]);
    const rest = others.files > 0 ? `${size(others.bytes)} in ${count(others.files, "other file")}` : "";
    fill($("marked"), lines, rest);
  }

  function markedInChosen() {
    const block = map.blocks[told];
    if (alone !== null || (!block.is_folder && block.item !== null)) {
      return toldInfo.is_marked ? "It is marked as downloaded." : "It is not marked as downloaded, which does not say where it is from.";
    }
    const bytes = lit.arrived[told];
    return `${bytes > 0 ? size(bytes) : "Nothing"} in it is marked as downloaded.`;
  }

  // The tabs

  /** Everything that differs from tab to tab. All of them show the same blocks in another way, so a
   * change of the tab asks for no new map. In the order of the page:
   *
   * - `name`: on the tab.
   * - `isThere`: false if there is nothing to show in it. Then there is no such tab.
   * - `hasPeriod`: true if it goes by the period that is chosen.
   * - `only`: the parts of the page that are there in this tab and not in every other one.
   * - `top`: writes the large line and those below it.
   * - `spoken`: the same for a screen reader, in sentences.
   * - `question`: what it asks about the blocks of the map. The number of the map is added to it.
   * - `lit`: makes from the answer what `light` in map.js needs.
   * - `paint`: what draws that on the blocks, if it is not `light`.
   * - `key`: writes what the colours mean, once `lit` is there.
   * - `inChosen`: its line in the details of a block or file. */
  const tabs = {
    arrived: {
      name: "Arrived",
      isThere: true,
      hasPeriod: true,
      only: ["lengths", "shown", "old-key", "period", "lists", "as-text"],
      top() {
        $("also").textContent = alsoText;
        // While the slider moves, the light of the map is there before the lists.
        if (answered?.period !== period) return;
        const { total } = answered.lists.arrived;
        $("answer").textContent = headline(total, period);
        $("files").textContent = about(total);
      },
      spoken() {
        // Said when the lists are there.
        if (answered?.period !== period) return [];
        const { total, kinds } = answered.lists.arrived;
        const amount = kinds.find((one) => one.kind === kind) ?? { files: 0, bytes: 0 };
        return [`${headline(total, period)}.`, alsoText, ...(kind ? [onlyLit(kind, amount, period)] : [])];
      },
      question: ({ period: { from, until }, file, kind }) => ({ ask: "light", from, until, file, kind }),
      lit: (answer, { kind }) => ({ ...answer, kind }),
      key({ period: during }) {
        $("answer").textContent = headline(lit.total, during);
        $("files").textContent = about(lit.total);
        const { kind: only } = lit;
        showWhatIsLit(only ? onlyLit(only, lit.of_kind.total, during) : "Arrived", only !== null);
      },
      inChosen: arrivedInChosen,
    },
    changed: {
      name: "Changes",
      isThere: compared !== null,
      hasPeriod: false,
      only: ["shown", "gone-key", "changes", "as-text"],
      top() {
        $("answer").textContent = changedHeadline();
        $("files").textContent = changedSpace();
        $("also").textContent = shrankLine();
      },
      spoken: () => [changedHeadline(), shrankLine()],
      question: () => ({ ask: "compare" }),
      // The same light as for what arrived, with its own words, and no marks for what may have grown:
      // here, how much is measured.
      lit: ({ blocks: arrived, gone_blocks: gone }) => ({ arrived, may_have_grown: [], gone, words: "new or grown" }),
      // The folder that fills the map has no edge, so what is gone from it and from no block inside
      // stands here.
      key() {
        showWhatIsLit(`New or grown since ${then}`);
        const here = lit.gone[0] > 0 ? `, ${size(lit.gone[0])} from ${trail.at(-1).name} itself` : "";
        $("gone-here").textContent = `Gone${here}`;
      },
      inChosen: changedInChosen,
    },
    age: {
      name: "Age",
      isThere: true,
      hasPeriod: false,
      only: ["age-key"],
      top() {
        // Known after the first answer about the map, and `key` comes back here then.
        if (!ages) return;
        const { text, files } = oldest();
        $("answer").textContent = text;
        $("files").textContent = about({ files });
        $("also").textContent = AGE_NOTE;
      },
      spoken: () => (ages ? [`${oldest().text}.`, AGE_NOTE] : []),
      question: () => ({ ask: "age" }),
      lit: ({ steps, blocks: parts }, { step: only }) => ({ steps, parts, only }),
      paint: stack,
      key() {
        if (ages) return;
        ages = lit.steps;
        fillAges();
        this.top();
        speak();
      },
      inChosen: ageInChosen,
    },
    downloaded: {
      name: "Downloaded",
      isThere: true,
      hasPeriod: false,
      only: ["shown", "downloads"],
      top() {
        // As for the age.
        if (!downloads) return;
        $("answer").textContent = downloadedHeadline();
        $("files").textContent = about(downloads.total);
        $("also").textContent = MARK_NOTE;
        $("downloads").hidden = downloads.files.length === 0;
      },
      spoken: () => (downloads ? [`${downloadedHeadline()}.`, MARK_NOTE] : []),
      question: () => ({ ask: "downloaded" }),
      // The same light as for what arrived. page.css makes it teal.
      lit: ({ blocks: arrived, ...found }) => ({ arrived, may_have_grown: [], found, words: "marked" }),
      key() {
        showWhatIsLit("Marked as downloaded");
        if (downloads) return;
        downloads = lit.found;
        fillDownloads();
        this.top();
        speak();
      },
      inChosen: markedInChosen,
    },
  };
  /** The one that is on the page. */
  let tab = compared ? tabs.changed : tabs.arrived;

  function speak() {
    $("spoken").textContent = tab.spoken().join(" ");
  }

  function showTab() {
    for (const choice of $("tabs").children) {
      const isChosen = tabs[choice.value] === tab;
      choice.setAttribute("aria-selected", String(isChosen));
      // One stop for the Tab key, and the arrow keys go on from there.
      choice.tabIndex = isChosen ? 0 : -1;
      if (isChosen) $("panel").setAttribute("aria-labelledby", choice.id);
    }
    // For the colours that only one tab has.
    $("panel").dataset.tab = Object.keys(tabs).find((name) => tabs[name] === tab);
    for (const id of Object.values(tabs).flatMap(({ only }) => only)) $(id).hidden = !tab.only.includes(id);
    tab.top();
    showBiggest();
    run(showLight);
  }

  function chooseTab(next) {
    if (tab === next) return;
    tab = next;
    forgetLine();
    const top = scrollY;
    showTab();
    scrollTo(0, top);
    speak();
  }

  function makeTabs() {
    const names = Object.keys(tabs).filter((name) => tabs[name].isThere);
    if (names.length > 1) {
      $("panel").setAttribute("role", "tabpanel");
      $("tabs").hidden = false;
      $("tabs").replaceChildren(
        ...names.map((name) => {
          const made = element("button", tabs[name].name);
          Object.assign(made, { type: "button", id: `tab-${name}`, value: name });
          made.setAttribute("role", "tab");
          made.setAttribute("aria-controls", "panel");
          made.addEventListener("click", () => chooseTab(tabs[name]));
          return made;
        }),
      );
    }
    showTab();
  }

  $("tabs").addEventListener("keydown", (event) => {
    if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) return;
    const all = [...$("tabs").children];
    const at = all.indexOf(event.target);
    const next = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: all.length - 1 }[event.key];
    if (at < 0 || next === undefined) return;
    event.preventDefault();
    const chosen = all.at(next % all.length);
    chooseTab(tabs[chosen.value]);
    chosen.focus({ preventScroll: true });
  });

  $("again").addEventListener("click", () =>
    run(async () => {
      $("again").disabled = true;
      try {
        await readAgain();
      } finally {
        $("again").disabled = false;
      }
      // A new page for the new reading, with nothing left of this one.
      isOver = true;
      observer?.disconnect();
      clearTimeout(resting);
      clearTimeout(resized);
      if ($("box").open) $("box").close();
      $("drive").replaceWith(fresh.drive.cloneNode(true));
      $("box").replaceWith(fresh.box.cloneNode(true));
      $("error").hidden = true;
      await show(asked, reveal, readAgain);
    }),
  );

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
  $("again").hidden = !readAgain;
  $("again").parentElement.hidden = !readAgain;
  const { files, bytes } = drive.total;
  $("size").textContent = `${letter}: has ${size(bytes)} in ${count(files, "file")}.`;
  let observer = null;
  let resized = 0;
  if (compared) fillChanges();
  makeTabs();
  if (compared) {
    speak();
    $("tabs").querySelector("[aria-selected=true]").focus({ preventScroll: true });
  }
  await showDays();
  await showMap();
  await showLists();

  async function fitAgain() {
    await showDays();
    await showMap();
  }
  let width = $("map").clientWidth;
  observer = new ResizeObserver(() => {
    if ($("map").clientWidth === width) return;
    width = $("map").clientWidth;
    clearTimeout(resized);
    resized = setTimeout(() => run(fitAgain), 150);
  });
  observer.observe($("map"));
}
