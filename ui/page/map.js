// The treemap. All names go in as text, never as HTML.

import { safe, size } from "./text.js";

/** Names are only useful in blocks of at least this size, in pixels, and sizes need more room. This is
 * for blocks with nothing inside. The layout says which others have a name, and how high it is. */
const ROOM = { name: { width: 56, height: 19 }, size: { width: 76, height: 42 } };

/** The names of a chain of folders in one line. If they don't fit into `room`, the first ones are left
 * out, because the last one says the most. `measure` gives the width of a text. */
export function chainName(names, room, measure) {
  for (let from = 0; from < names.length - 1; from += 1) {
    const text = [...(from > 0 ? ["…"] : []), ...names.slice(from)].join(" › ");
    if (measure(text) <= room) return text;
  }
  return names.length > 1 ? `… › ${names.at(-1)}` : names[0];
}

/** Measures without drawing anything on the page. */
function measuring(box) {
  const context = document.createElement("canvas").getContext("2d");
  const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
  // As .open > .name in page.css, the widest that a name can be.
  context.font = `600 ${0.75 * rem}px ${getComputedStyle(box).fontFamily}`;
  return (text) => context.measureText(text).width;
}

const element = (name, className) => {
  const made = document.createElement(name);
  made.className = className;
  return made;
};

/** Puts the blocks into `box`, and gives what `light` needs. */
export function draw(box, { blocks }) {
  const open = new Set(blocks.map((block) => block.inside));
  let measure = null;
  const nameOf = ({ name, chain, rect }, isOpen) => {
    if (!chain) return safe(name);
    measure ??= measuring(box);
    // How much arrived is on the same line, and says more than where the chain starts.
    const amount = isOpen ? measure(" · 88.8 GB arrived") : 0;
    return chainName([...chain, name].map(safe), rect[2] - 12 - amount, measure);
  };
  const drawn = blocks.map((block, at) => {
    if (at === 0) return null;
    const [left, top, width, height] = block.rect;
    const outside = element("div", open.has(at) ? "block open" : "block");
    Object.assign(outside.style, {
      left: `${left}px`,
      top: `${top}px`,
      width: `${width}px`,
      height: `${height}px`,
    });
    outside.style.setProperty("--edge", `${block.edge}px`);
    outside.dataset.at = at;
    if (block.is_folder && block.item !== null) outside.classList.add("folder");
    const part = element("i", "part");
    if (!open.has(at)) outside.append(part);
    let more = null;
    const hasRoom = ({ width: least, height: low }) => width >= least && height >= low;
    if (block.name !== undefined && (open.has(at) ? block.title : hasRoom(ROOM.name))) {
      const name = element("span", "name");
      if (open.has(at)) name.style.setProperty("--title", `${block.title}px`);
      name.append(nameOf(block, open.has(at)));
      if (open.has(at) || hasRoom(ROOM.size)) {
        more = element("small", "");
        name.append(more);
      }
      outside.append(name);
    }
    return { outside, part, more, isOpen: open.has(at) };
  });
  box.replaceChildren(...drawn.flatMap((block) => (block ? [block.outside] : [])));
  return drawn;
}

/** Shows what arrived, or with `words`, what else is lit, such as what is new or grew since a first
 * reading. Changes only classes, heights and texts, so it is quick enough to follow the slider. */
export function light(drawn, { blocks }, lit) {
  const { arrived: all, may_have_grown: grown, of_kind: ofKind, gone, words = "arrived" } = lit;
  // With a kind chosen, only that is lit, and the texts must not sound like all that arrived.
  const [arrived, what] = ofKind ? [ofKind.arrived, "lit"] : [all, words];
  const marked = new Set(grown);
  drawn.forEach((block, at) => {
    if (!block) return;
    const { bytes, rect } = blocks[at];
    const share = bytes > 0 ? Math.min(1, arrived[at] / bytes) : 0;
    const { classList, dataset } = block.outside;
    if (!block.isOpen) {
      // From another tab.
      block.part.style.background = "";
      delete dataset.step;
      // What arrived is never too small to see.
      const height = share > 0 ? Math.max(2, share * rect[3]) : 0;
      block.part.style.height = `${height}px`;
      classList.toggle("full", height >= rect[3] - 1);
      classList.toggle("some", height > 0 && height < rect[3] - 1);
      classList.toggle("grown", marked.has(at));
    }
    if (!block.more) return;
    const lost = gone?.[at] > 0 ? [`${size(gone[at])} gone`] : [];
    if (block.isOpen) {
      const amounts = [...(arrived[at] > 0 ? [`${size(arrived[at])} ${what}`] : []), ...lost];
      block.more.textContent = amounts.map((text) => ` · ${text}`).join("");
    } else {
      const isPart = share > 0 && share < 0.995;
      block.more.textContent = [isPart ? `${size(arrived[at])} ${what}` : size(bytes), ...lost].join(", ");
    }
  });
}

/** Fills the blocks with the colours of steps. `parts` has the bytes of each step for each block. Where
 * there is more than one, they are stacked by their share, with the oldest at the bottom and what is
 * unknown on top. With `only`, that step alone is lit. */
export function stack(drawn, { blocks }, { parts, only }) {
  drawn.forEach((block, at) => {
    if (!block) return;
    const { bytes, rect } = blocks[at];
    const own = parts[at];
    const lit = only === null ? null : own[only];
    if (!block.isOpen) {
      const { classList, dataset } = block.outside;
      classList.remove("full", "some", "grown");
      const there = own.flatMap((amount, step) => (amount > 0 && (lit === null || step === only) ? [step] : []));
      const isWhole = there.length === 1 && own[there[0]] === bytes;
      dataset.step = isWhole ? there[0] : there.length > 0 ? "mixed" : "none";
      block.part.style.height = "100%";
      // Each layer goes from the bottom to the top of its step, and lies over those after it.
      const order = [4, 3, 2, 1, 0, 5].filter((step) => there.includes(step));
      let up = 0;
      const layers = order.map((step) => {
        up += (100 * own[step]) / bytes;
        // One step alone is never too small to see, as what arrived.
        const height = lit === null ? `${up}%` : `${Math.max(2, (up * rect[3]) / 100)}px`;
        return `var(--step-${step}) bottom / 100% ${height} no-repeat`;
      });
      block.part.style.background = isWhole ? `var(--step-${there[0]})` : layers.join(", ") || "none";
    }
    if (!block.more) return;
    const isPart = lit > 0 && lit / bytes < 0.995;
    if (block.isOpen) block.more.textContent = lit > 0 ? ` · ${size(lit)} lit` : "";
    else block.more.textContent = isPart ? `${size(lit)} lit` : size(bytes);
  });
}

/** Puts an edge into `box` for every block that something is gone from. They lie above all blocks, so
 * that they can be seen however thin the block's own edge is, and change nothing inside of it. The
 * folder that fills the map has no edge. */
export function markGone(box, { blocks }, gone) {
  const marks = blocks.flatMap(({ rect: [left, top, width, height] }, at) => {
    if (at === 0 || !(gone[at] > 0)) return [];
    const mark = element("i", "lost");
    Object.assign(mark.style, { left: `${left}px`, top: `${top}px`, width: `${width}px`, height: `${height}px` });
    // In a very small block, most of what is inside stays free.
    mark.style.setProperty("--thick", `${Math.max(1.5, Math.min(3, width / 5, height / 5))}px`);
    return [mark];
  });
  box.replaceChildren(...marks);
}

/** How much of `own`, which has an amount for each block itself, is in a block with everything in it. */
export function within(blocks, own, at) {
  const isIn = (block) => block === at || (block !== null && isIn(blocks[block].inside));
  return own.reduce((sum, amount, block) => (amount > 0 && isIn(block) ? sum + amount : sum), 0);
}

/** The next block in the same folder, for the arrow keys. `null` if there is none that way. */
export function nextBlock(blocks, at, key) {
  const way = { ArrowLeft: [0, -1], ArrowRight: [0, 1], ArrowUp: [1, -1], ArrowDown: [1, 1] }[key];
  if (!way) return null;
  const [axis, sign] = way;
  const side = 1 - axis;
  const here = blocks[at].rect;
  let best = null;
  let shortest = Infinity;
  blocks.forEach(({ inside, rect }, other) => {
    if (other === at || other === 0 || inside !== blocks[at].inside) return;
    const [first, second] = sign > 0 ? [here, rect] : [rect, here];
    const gap = second[axis] - (first[axis] + first[axis + 2]);
    if (gap < -0.5) return;
    // One that is right beside this one, and not only further that way, comes first.
    const start = Math.max(here[side], rect[side]);
    const end = Math.min(here[side] + here[side + 2], rect[side] + rect[side + 2]);
    const middles = here[side] + here[side + 2] / 2 - (rect[side] + rect[side + 2] / 2);
    const distance = gap * 4 + (end > start ? 0 : 10_000) + Math.abs(middles);
    if (distance < shortest) [best, shortest] = [other, distance];
  });
  return best;
}
