charlie

# WhatFilled — v0.3.0 2/3: The Biggest Day
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` first, then `PLAN.md`. The window starts with "115.9 GB arrived in the last 7 days", and the days are bars behind the slider (`showDays` in `ui/page/page.js`). **Which day it was has to be found by eye**, and when the window is narrow, one bar stands for several days. The numbers are there already: the `timeline` question in `ui/bridge` takes the start of any days and gives the bytes of each. This log is 2 of the v0.3.0 set (V4 say what things are → V5 the biggest day → V6 copy as text, and the release).

**The biggest day = the day in the chosen period on which the most bytes arrived.**

This log builds only that line and a click on it. It does **not** build alerts, comparisons between periods, or a guess about *why* that day was big.

## Decisions
Proposed by Claude. Charlie chose the three features on 2026-12-19, and has not reviewed the details yet.

- **It belongs to the chosen period,** not to the whole timeline. The line stands under the large answer, so it must be about the same files. The other choice would be the biggest day of the 90 days shown. On a new PC, that would nearly always be the day when Windows was installed. **This is the decision to look at first.**
- **The words:** "The biggest day was Dec 14: 39.8 GB." Not "most arrived on", because that sounds like more than half.
- **Only arrived.** It never includes what may have grown, because the two answers stay apart.
- **Days are the user's own days,** from `dayStarts`, also when the clocks change. "The last 7 days" starts in the middle of a day. That first day counts only with the part that is in the period.
- **A click chooses that day, and the number stays the same.** If only a part of a day was counted, only that part is chosen, and the answer says from what time.
- **There is a way back:** after the click, the line offers the period from before. Otherwise a period that was set by hand would be lost.
- **No line** if the period is one day or shorter, or if nothing arrived.
- **No change in Rust** is expected. The page asks the `timeline` question that exists. If that turns out not to be enough, say so in the report.
- **Not in the command.** Its list already has the dates on every line.
- Thin feature: two stages.

---

## Before Stage 1 (Charlie, once)
- Look at the first decision above.
- V4 is merged. Create `updatelog/v5` from `main`.

No stage of this log needs an admin prompt.

---

# Stage 1 — Find It, Show It, Choose It

```
Show the biggest day of the chosen period, and let a click choose it.

1. ui/page/time.js: pure functions that split a period into its days, the first and the last one cut
   to the period, and that pick the biggest. If two are equal, take the later one.
2. Ask for it together with the lists, after the slider rests, and not at every step of the slider.
   An answer for an old period must not be shown, as in showLists. While the slider moves, the line
   must not show a day of another period.
3. Put the line under the large answer as a real button, so that the keyboard works. Keep its space
   free while it is empty, so that the map doesn't jump.
4. A click sets the period. `words` gets what it needs for a part of a day. After it, the line offers
   the period from before. Any other change of the period removes that offer.
5. The slider, the bars, the buttons for 24 hours, 7 days and 30 days, the map and the lists must all
   show the chosen day. If the day is before the days that the slider shows, check what happens.
6. A screen reader hears the new answer once, and the focus is not lost when the line changes.
7. Follow docs/design.md. No animation.

Verify: the full check set for both workspaces, the demo build, and node --test for
ui/demo/tests/demo.test.mjs and ui/page-tests/page.test.mjs. New tests: days of 23 and 25 hours, a
period that starts and ends in the middle of a day, a tie, nothing arrived, one day only, 5 years, and
that the number before and after the click is the same. Add the click to the browser test, which runs
on CI. Report how long the question takes for 5 years in the demo.
```

## Stage 1 Report

_Pending._

---

# Stage 2 — Coherence + Verify

```
Check that the line always tells the truth, and write it down.

1. Run the full check set for both workspaces, and wait for CI and fuzzing.
2. Walk through the demo: every button, both handles, a bar, the line, the way back, all three
   lengths of the timeline, 360 pixels, light, dark, a contrast theme, and the keyboard only. Compare
   the number in the line with the lists each time.
3. LIMITS.md: what was deleted since is missing, so the biggest day is the biggest of what is still
   there. Say it beside "Periods in the past are less complete", if it isn't clear from there.
4. docs/design.md: how the line looks, if it needed anything new.
5. NOW.md: V5 is done, and the biggest day is in the working list, not released yet.

Verify: the full check set and CI green. Report what was skipped and why.
```

## Stage 2 Report

_Pending._

---

# After These Stages
- "What filled this drive, and when?" has a direct answer to "when", without reading bars.
- **Next:** `UPDATELOGV6.md`, copying the answer, and then the release of all three.
