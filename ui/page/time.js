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

/** The moments at which the days of a period start, the first one cut to the period. None if the
 * period is one day or shorter, because then there is no biggest day to find. */
export function daysIn({ from, until }, now) {
  const end = until ?? now;
  const first = new Date(from);
  const [year, month, day] = [first.getFullYear(), first.getMonth(), first.getDate()];
  const starts = [from];
  for (let next = 1; ; next += 1) {
    const start = new Date(year, month, day + next).getTime();
    if (start >= end) break;
    starts.push(start);
  }
  return starts.length > 1 && end - from > 24 * HOUR ? starts : [];
}

/** The day on which the most arrived, as a period of its own, or nothing. `days` has the bytes for
 * each of `starts`. If two are equal, it is the later one. */
export function biggestOf(starts, days, until) {
  const bytes = Math.max(0, ...days.map((day) => day.bytes));
  if (bytes === 0) return null;
  const at = days.findLastIndex((day) => day.bytes === bytes);
  return { bytes, day: { from: starts[at], until: starts[at + 1] ?? until } };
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
    // All of the period is before the slider, so there is no day to move to.
    if (period.until !== null && period.until <= days[0]) return period;
    const until = Math.ceil(position(period.until, days, now));
    return { from: days[Math.max(0, Math.min(at, until - 1))], until: period.until };
  }
  const end = Math.max(at, Math.floor(position(period.from, days, now)) + 1);
  return { from: period.from, until: end >= days.length ? null : days[end] };
}

/** "in the last 7 days", "since Dec 3", "from Dec 3 to Dec 9", "on Dec 3", and "on Dec 3 after 14:05"
 * for a part of a day. */
export function words({ from, until, hours }, now) {
  if (hours === 24) return "in the last 24 hours";
  if (hours) return `in the last ${hours / 24} days`;
  const thisYear = new Date(now).getFullYear();
  const first = date(from, thisYear, false);
  if (until === null) return `since ${first}`;
  // `until` is the start of the day after.
  const end = date(until - 1, thisYear, false);
  if (first !== end) return `from ${first} to ${end}`;
  const isCut = from !== dayStarts(from, 1)[0];
  return isCut ? `on ${first} after ${date(from, thisYear, true).slice(-5)}` : `on ${first}`;
}
