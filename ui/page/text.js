// Words, numbers and dates, as the command writes them. crates/cli/tests/words.txt has examples
// that are checked for both.

const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/** For a period up to this long, the time of day is shown too: 2 days. */
const SHORT = 2 * 86_400_000;

/** Replaces what could change how the text around a name looks: control characters, line breaks,
 * and marks that turn the direction of the text. */
export const safe = (text) =>
  text.replace(/[\p{Cc}\u061C\u200E\u200F\u2028-\u202E\u2066-\u2069\uFEFF]/gu, "\uFFFD");

/** As Windows shows sizes: 1 KB is 1024 bytes. */
export function size(bytes) {
  let value = bytes;
  let unit = "bytes";
  for (const larger of ["KB", "MB", "GB", "TB", "PB"]) {
    // Not 1024, so that nothing is rounded to 1024 of a unit.
    if (value < 1023.5) break;
    value /= 1024;
    unit = larger;
  }
  return `${rounded(value, ["GB", "TB", "PB"].includes(unit) ? 1 : 0)} ${unit}`;
}

/** How full a drive is: "14.2 GB free of 476.0 GB". */
export const space = ({ free, total }) => `${size(free)} free of ${size(total)}`;

/** Halves go to the even digit, as in Rust: 2.5 is 2. `toFixed` would make it 3. */
function rounded(value, digits) {
  const scaled = value * 10 ** digits;
  const below = Math.floor(scaled);
  const isHalf = scaled - below === 0.5;
  return (isHalf && below % 2 === 0 ? below / 10 ** digits : value).toFixed(digits);
}

/** With commas between the thousands. */
export const number = (value) => String(value).replace(/\B(?=(\d{3})+$)/g, ",");

/** "1 file", "2 files". */
export const count = (many, what) => `${number(many)} ${what}${many === 1 ? "" : "s"}`;

/** Such as "Dec 1", with the year if it is not `thisYear`, and the time if it is wanted. */
export function date(when, thisYear, withTime) {
  const time = new Date(when);
  if (Number.isNaN(time.getTime())) return "unknown date";
  const year = time.getFullYear();
  let text = `${MONTHS[time.getMonth()]} ${time.getDate()}`;
  if (year !== thisYear) text += ` ${year}`;
  const two = (value) => String(value).padStart(2, "0");
  if (withTime) text += ` ${two(time.getHours())}:${two(time.getMinutes())}`;
  return text;
}

/** How dates are shown for a period. */
export function dates(from, now) {
  const thisYear = new Date(now).getFullYear();
  const one = (when) => date(when, thisYear, now - from <= SHORT);
  const range = ([first, last]) => {
    const [a, b] = [one(first), one(last)];
    return a === b ? a : `${a} to ${b}`;
  };
  return { one, range };
}

/** A path on the drive, safe to show. */
export const path = (letter, text) => `${letter}:\\${safe(text)}`;

/** What has no path. */
export const group = (kind) =>
  ({
    ntfs: "files that NTFS keeps for itself",
    unknown: "files whose folder could not be found",
  })[kind];

/** A kind of files inside of a sentence: "videos", "other files". */
export const filesOf = (kind) => (kind === "Other" ? "other files" : kind.toLowerCase());

/** Where something arrived. */
export function place({ kind, path: text }, letter) {
  if (kind === "in") return path(letter, text);
  if (kind === "elsewhere") return `elsewhere in ${path(letter, text)}`;
  return group(kind);
}

/** Everything that makes the answer incomplete. */
export function gaps({ unreadable, arrived, may_have_grown: grown }) {
  const texts = [];
  if (unreadable > 0) {
    const records = count(unreadable, "record");
    texts.push(`${records} of the drive's index could not be read. Their files are missing here.`);
  }
  const future = arrived.in_future;
  if (future.files > 0) {
    const files = `${count(future.files, "file")} (${size(future.bytes)})`;
    texts.push(`${files} with a created date in the future, not counted.`);
  }
  if (grown.in_future > 0) {
    const files = count(grown.in_future, "large file");
    texts.push(`${files} with a modified date in the future, not shown.`);
  }
  return texts;
}

/** When the first reading was: "14:02" on the same day as `now`, or "Dec 19 14:02". */
export function moment(when, now) {
  const [then, today] = [new Date(when), new Date(now)];
  const sameDay = then.toDateString() === today.toDateString();
  const text = date(when, today.getFullYear(), true);
  return sameDay ? text.split(" ").at(-1) : text;
}

/** What changed since the first reading, in one line. New and grown are together, because both filled
 * the drive. What is gone is never subtracted from that. The page says what shrank in its own line. */
export function changed({ new: added, grew, shrank, gone }, withShrank = true) {
  const more = added.total.bytes + grew.total.bytes;
  const parts = [];
  if (added.total.files + grew.total.files > 0) parts.push(`${size(more)} new or grown`);
  if (gone.total.files > 0) parts.push(`${size(gone.total.bytes)} gone`);
  if (withShrank && shrank.total.files > 0) parts.push(`${size(shrank.total.bytes)} less in files that shrank`);
  return parts.join(", ");
}

/** How the free space changed: "4.2 GB less than at 14:02". Empty if either is not known. */
export function spaceSince([before, after], at) {
  if (!before || !after) return "";
  const difference = after.free - before.free;
  if (difference === 0) return `the same as at ${at}`;
  return `${size(Math.abs(difference))} ${difference < 0 ? "less" : "more"} than at ${at}`;
}
