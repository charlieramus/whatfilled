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

**Done. "The biggest day was Dec 15: 59.7 GB." stands under the large answer, a click chooses that day, and the same line then leads back. No change in Rust was needed.**

**The first decision** is used as it was proposed: the line is about the chosen period, not the whole timeline. Charlie has not said anything about it yet, and it is easy to change.

**How it works**
- **The days** (`daysIn` in `ui/page/time.js`) start where the period starts, and then at each midnight in local time. An end in the middle of a day cuts the last one. `biggestOf` picks the day, and the later one of two equal ones.
- **The question** is the `timeline` one that exists. Its last day always goes on until now, so for a period with an end the page asks for one day more and leaves that one out.
- **When:** together with the lists, after the slider rests. The line is empty from the first step of the slider until then, and an answer for an old period is thrown away.
- **The click** sets the period, and the line says "Back to what arrived in the last 7 days". Going back shows the old line again at once, because it is still known. Any other change of the period removes the offer.
- **It is one button that only changes its text,** so the focus stays on it. While it is empty, it can't be reached, but it keeps its space.
- **A part of a day:** `words` now says "on Dec 13 after 07:44". This also makes the sentence right if the slider leaves only the first, cut day of "the last 7 days".

**A day before the slider.** This happens if a period is chosen with "5 years", and the slider then shows 90 days again. After the click, the slider gets the shortest length that has the day. Going back keeps that length. There was also an old mistake: in that state, moving the left handle made a period that ended before it started. Now the handle doesn't move.

**What differs from the plan**
- **The quiet line under the answer is two lines now,** with the biggest day between them: "On C:, in 611 files.", then the biggest day, then "Separately, 4 large files may have grown." If it came last, it could be read as the day on which those files grew. This needs about 55 pixels more above the map.
- **What a screen reader hears** is now made from the answer itself, and not copied from the page. Before, it could be the old sentence if the map was slower than the lists.

**Tried in Edge without a window,** on the demo, in the time zone of Berlin:
- Enter on the line, and Enter again: 120.0 GB, 59.7 GB, 120.0 GB. The focus stays, and each new answer is announced once.
- After the click the handles, the bars, the pressed button, the total of the list and the answer all show the one day. The same for a period set by hand, which comes back as it was.
- No line for 24 hours, for a single day, and for a period in which nothing arrived.
- The map stays in the same place, at 1240 and at 360 pixels. Light, dark and a contrast theme were looked at. No errors, and nothing is wider than the page.

**Time for 5 years in the demo:** about 11 ms for 1,826 days, and under 1 ms for 7 or 30 days. This is the question alone, in Node, with the WebAssembly of the demo and its small disk. It was not measured on a real drive.

**Verify:** format, clippy and `cargo deny check` pass for both workspaces, and the WebAssembly build and the demo build too. All tests pass: 156 and 14 with Rust, and 17 with `node --test`, 5 of them new. The new tests cover days of 23 and 25 hours, a period that starts and ends in the middle of a day, a tie, nothing arrived, one day only, 5 years, and the same number before and after the click. **Not run here:** the new click in `browser.test.mjs`, which runs on CI in Firefox and Chrome. `/verify` passes its build and its lint check, and then never ends here, because of that same test without `DRIVERS` (see the reports of V4).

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

**Done. In every state that was tried, the line has the same number as the list for that day. It is written down, and nothing is released or merged.**

**1. The full check set** passes on this state: format, clippy and `cargo deny check` for both workspaces, the WebAssembly build, 156 and 14 tests with Rust, and 17 with `node --test`. The demo was built in Stage 1, and no code changed since. CI and fuzzing are green for Stage 1 (`86f2963`). That includes the browser test, where the new click works in Firefox 162 and Chrome 159. This stage's own CI run starts with its commit, so its result can't be in here.

**2. The walk through the demo,** in Edge without a window, by a script that made 235 comparisons. All of them were right:
- **Four looks:** light, dark, a contrast theme, and 360 pixels.
- **In each one, 12 periods:** the buttons for 24 hours, 7 days and 30 days, and for each length of the timeline (90 days, 1 year, 5 years) the left handle, the right handle, and the highest bar.
- **For each period:** the answer and the list have the same total. If there is a line, it was clicked: the answer and the list then show its number and its day, and where one bar is one day, the bar says the same. The way back gives the old answer, line and pressed button again.
- **Keyboard only:** Tab goes from the links to the line, the three buttons, the map and the two handles. Enter chooses the day and goes back, with the focus still there. The arrow keys on the handles bring a new line. While there is no line, Tab doesn't stop at it.
- No errors, and nothing is wider than the page.

The buttons and the line got real mouse and key events. The bars, the length of the timeline and the handles were set by script in the four looks, and the handles by real keys in the walk with the keyboard.

**3. `LIMITS.md`:** the biggest day is the biggest of what is still there, and can be another one than it was then. It stands in "Periods in the past are less complete".

**4. `docs/design.md`:** the biggest day is in the order of the page. Two new rules: how a button inside of text looks, and that a line that can be empty keeps its space.

**5. `NOW.md`:** V5 is done, and the biggest day is in the working list, not released yet.

**Skipped, and why**
- **A real drive:** planned for V6, with one admin prompt for all three features. How long the question takes there for 5 years is not known either.
- **The window itself** was compiled and its tests ran, but it was not opened. It shows the same page as the demo.
- **A real screen reader.** It was only checked that the text for it changes once for each new answer.
- **The pictures of the demo** are from before V4. V6 makes them again.
- **`/verify`** does not finish on this computer, as in Stage 1. All its tests ran directly instead, and the browser test on CI.

---

# After These Stages
- "What filled this drive, and when?" has a direct answer to "when", without reading bars.
- **Next:** `UPDATELOGV6.md`, copying the answer, and then the release of all three.
