// The period, and the days behind the slider.

import { date } from "./text.js";

const HOUR = 3_600_000;

/** The moments at which the last `many` days start in local time, the oldest first. Not always 24
 * hours apart, because of summer time. */
export function dayStarts(now, many) {
  const today = new Date(now);
  const [year, month, day] = [today.getFullYear(), today.getMonth(), today.getDate()];
  return Array.from({ length: many }, (_, at) =>
    new Date(year, month, day - (many - 1 - at)).getTime(),
  );
}

/** Puts days together until there are at most `most` bars. The last bar ends today. */
export function bars(days, most) {
  const each = Math.max(1, Math.ceil(days.length / Math.max(1, most)));
  const result = [];
  for (let end = days.length; end > 0; end -= each) {
    const first = Math.max(0, end - each);
    const bytes = days.slice(first, end).reduce((sum, day) => sum + day.bytes, 0);
    result.unshift({ first, end, bytes });
  }
  return result;
}

/** A period up to now, as long as a button says. */
export const last = (hours, now) => ({ from: now - hours * HOUR, until: null, hours });

/** Where a moment is on the slider: 0 is the start of the first day, and `days.length` is now. */
export function position(when, days, now) {
  if (when === null || when >= now) return days.length;
  if (when <= days[0]) return 0;
  const at = days.findLastIndex((start) => start <= when);
  const end = days[at + 1] ?? now;
  return at + (when - days[at]) / (end - days[at]);
}

/** The period after one of the handles was moved to the start of a day. The other end stays. */
export function moved(period, handle, at, days, now) {
  if (handle === "from") {
    const until = Math.ceil(position(period.until, days, now));
    return { from: days[Math.max(0, Math.min(at, until - 1))], until: period.until };
  }
  const end = Math.max(at, Math.floor(position(period.from, days, now)) + 1);
  return { from: period.from, until: end >= days.length ? null : days[end] };
}

/** "in the last 7 days", "since Dec 3", "from Dec 3 to Dec 9", "on Dec 3". */
export function words({ from, until, hours }, now) {
  if (hours === 24) return "in the last 24 hours";
  if (hours) return `in the last ${hours / 24} days`;
  const thisYear = new Date(now).getFullYear();
  const first = date(from, thisYear, false);
  if (until === null) return `since ${first}`;
  // `until` is the start of the day after.
  const end = date(until - 1, thisYear, false);
  return first === end ? `on ${first}` : `from ${first} to ${end}`;
}
