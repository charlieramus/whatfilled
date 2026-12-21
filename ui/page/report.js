// The two answers as text, as the command writes them: crates/cli/src/report.rs. Both are tested
// with crates/cli/tests/report.txt.

import {
  changed,
  count,
  date,
  dates,
  gaps,
  moment,
  number,
  path,
  place,
  size,
  spaceSince,
  space as words,
} from "./text.js";

/** The most lines for each answer, as in the command. */
const PLACES = 8;
const GROWN = 5;

/** What a well-known file or folder is goes after its path. */
const note = (label) => (label ? ` (${label})` : "");

/** Size, date and place, one line each. The place comes last, because it can be long. */
function columns(lines) {
  const width = Math.max(0, ...lines.map(([, when]) => when.length));
  return lines.map(
    ([bytes, when, where]) => `  ${size(bytes).padStart(10)}  ${when.padEnd(width)}  ${where}`,
  );
}

function arrivedLines(arrived, letter, range) {
  const { files, bytes } = arrived.total;
  if (files === 0) return ["ARRIVED: nothing", ""];
  const lines = arrived.places
    .slice(0, PLACES)
    .map((entry) => [
      entry.bytes,
      range(entry.mostly),
      place(entry, letter) + note(entry.label),
    ]);
  // The answer has more places than fit here, and can have left out others itself.
  const rest = arrived.places.slice(PLACES);
  const others = rest.length + arrived.other_places;
  if (others > 0) {
    const sum = rest.reduce((sum, entry) => sum + entry.bytes, arrived.others.bytes);
    lines.push([sum, "", `in ${count(others, "other place")}`]);
  }
  return [
    `ARRIVED: ${size(bytes)} in ${count(files, "file")}`,
    ...columns(lines),
    `Arrived is not the same as "the drive grew by this much". What was deleted or replaced is`,
    "not subtracted.",
    "",
  ];
}

function grownLines(grown, letter, one, hasEnd) {
  const many = grown.files.length + grown.others;
  // The command has no periods with an end, so only the page says this.
  const past = [
    "Windows keeps only the last change of a file. Files that changed again after this period",
    "are missing here.",
  ];
  const end = hasEnd ? past : [];
  if (many === 0) return ["MAY HAVE GROWN: no large files", ...end];
  const shown = grown.files.slice(0, GROWN);
  const lines = shown.map((file) => [
    file.bytes,
    one(file.modified),
    path(letter, file.path) + note(file.label),
  ]);
  const when = hasEnd ? "in this period" : "since";
  return [
    `MAY HAVE GROWN: ${count(many, "large file")}, there before and changed ${when}`,
    ...columns(lines),
    ...(many > shown.length ? [`  and ${number(many - shown.length)} more`] : []),
    "These are full sizes and last changes. How much a file grew can't be measured.",
    ...end,
  ];
}

/** `lists` is the answer to the question with that name, for this period. `space` is null if it is not
 * known how full the drive is. `compared` is the answer to `compare`, if the drive was read again: it
 * adds one line after the two answers, and how the free space changed. The command has neither, and
 * the longest text still fits on 30 lines. */
export function report(lists, letter, { from, until }, now, space, compared = null) {
  const { one, range } = dates(from, now);
  const exact = (when) => date(when, new Date(now).getFullYear(), true);
  const hasEnd = until !== null;
  // `until` itself is not in the period, so this is "until Dec 10 00:00" and not "to Dec 9".
  const period = hasEnd ? `from ${exact(from)} until ${exact(until)}` : `since ${exact(from)}`;
  // The command has no periods with an end. Below one, this could be read as how full it was then.
  const at = compared && moment(compared.since, now);
  const since = compared ? spaceSince(compared.space, at) : "";
  const full = space ? [words(space) + (hasEnd ? " now" : "") + (since && `, ${since}`)] : [];
  const what = compared && (changed(compared) || "nothing");
  const missing = gaps(lists);
  const lines = [
    `${letter}: ${period}`,
    ...full,
    "",
    ...arrivedLines(lists.arrived, letter, range),
    ...grownLines(lists.may_have_grown, letter, one, hasEnd),
    ...(compared ? [`CHANGED SINCE ${at}: ${what}`] : []),
    ...(missing.length > 0 ? ["", "NOT COMPLETE", ...missing.map((gap) => `  ${gap}`)] : []),
  ];
  return `${lines.join("\n")}\n`;
}
