charlie

# WhatFilled — v0.6.0 2/4: The Map's Borders, and Pink for Gone
# Work on one stage at a time. Do NOT combine stages.

---

## Context
Read `NOW.md` ("New for v0.6.0", "Direction") and `docs/design.md`. V12 is done: gone files have names. Don't redo it. The map is laid out in `crates/view/src/layout.rs` and drawn by `ui/page/map.js`. `inner()` takes the same `edge` and `title` off every folder, however deep, so in files inside many folders the borders stack up and leave little room. This is log 2 of the v0.6.0 set (V12 → V13 → V14 map tabs and Age → V15 Downloaded and the release).

**A chain = a folder whose only content with any bytes is one other folder, and so on down. It is drawn as one box.**

This log changes how the map is drawn and adds one colour. It does **not** add tabs or other maps (V14, V15).

## Decisions
- **Borders shrink with depth** (Charlie, 2026-12-21), counted from the folder that the map shows, so clicking into a folder starts again at full size.
- **Chains become one box,** named `AppData › Local › Google`. A click goes to the last folder of the chain, and the trail above the map shows all of them. Proposed by Claude.
- **Pink = gone** (Charlie, 2026-12-21), only in the comparison. A gone file takes no space, so pink marks the folder it was in and never fills a block as if it had a size.
- **Never by colour alone.** Pink gets a pattern of its own and a text, because pink and orange can look alike.
- **Blocks still add up.** Areas stay in proportion inside each folder, as now.
- **CI:** don't wait for it between stages. Look at it once, on the last commit. No release build.
- Four stages.

---

# Stage 1 — Borders That Shrink

```
1. In crates/view/src/layout.rs, give each folder waiting to be divided its depth, and make its edge
   and its name strip smaller with depth: full at the first level, then thinner at each one, down to
   a hairline that never quite reaches zero. Deep folders lose the name strip once it takes too much
   of their height. Canvas keeps meaning the first level.
2. The CSS border of .block and the rounded corners of .open in ui/page/page.css add to this. Make
   them follow the same idea, without a second set of rules that can disagree with the first.
3. Tests in crates/view/tests/view.rs: the edge never grows with depth, a deep block gets more room
   than before, blocks stay inside their folder, and nothing is negative or NaN on a tiny canvas.
4. Compare before and after on the demo's disk and on a made-up path 12 folders deep: the area left
   for files, and the number of blocks.

Verify: fmt, clippy and tests for both workspaces, the demo build, node --test, the browser test.
Look at light, dark, forced colours and 360 pixels: neighbouring folders must still be told apart.
Report the before and after numbers.
```

## Stage 1 Report

_Pending._

---

# Stage 2 — Chains as One Box

```
1. In layout.rs, when a folder's only piece with any bytes is one folder, go on with that one in the
   same block, down to the first folder that has more in it. Empty files on the way don't stop it.
   The block is the last folder. Every folder of the chain belongs to this block in block_of.
2. Let the bridge give the names of the chain, and map.js draw them with "›" between. If there isn't
   room, shorten from the left: the last name says the most.
3. Check everything that leads to a block: a click, Enter and the arrow keys, going up again, a row of
   a list that leads to a folder in the middle of a chain, the mark, the details, and the light.
   Going up from the last folder must not be stuck in the chain.
4. Tests for: a chain of 2 and of 12, one that ends in files, one with a file beside the folder (no
   chain), one with only empty files beside it, and the drive's own top folder.

Verify: as in Stage 1, with the chain in the browser test, by mouse and by keyboard. Report how the
name reads aloud for a screen reader.
```

## Stage 2 Report

_Pending._

---

# Stage 3 — Pink for Gone

```
1. Let the bridge's answer to "compare" say, with a map, how many bytes are gone from each block.
   Use the innermost block of the folder that a gone file was in, or of the nearest one still there.
   Count every gone file, not only those with a name.
2. Draw it: a pink edge with a pattern of its own on that block, and "300 MB gone" beside its name
   where there is room. It must not change the height of the orange part, and must stay visible on
   a hairline border. What was directly in the folder that the map shows is said above the map.
3. Add pink to the colours in page.css, for light, dark, more contrast and forced colours, and to the
   key, which shows it only in the comparison. Check the contrast, and against orange and blue as
   seen with the common kinds of colour blindness.
4. A row under "gone" with a folder that still exists leads to that folder on the map now. The text
   that gone files have no place on the map changes with it.
5. Tests in the bridge, and in the browser test for the demo's second disk.

Verify: as in Stage 1. Report the colours with their contrast, and what the key says.
```

## Stage 3 Report

_Pending._

---

# Stage 4 — Coherence and Hand-off

```
1. docs/design.md: borders by depth, chains, and pink with its pattern. README.md and LIMITS.md only
   where they are no longer true.
2. Make the demo's two pictures (ui/demo/still-*.webp) again only in V15, after the tabs. Note it.
3. Time a map of the demo's disk and of a large made-up list, before and after this log. The slider
   must stay as quick as it was.
4. NOW.md: V13 in the table and under "New for v0.6.0, not released yet". Next is V14.
5. Run the full check set for both workspaces.

Verify: all checks green here, and CI and fuzzing green on the last commit. Report anything skipped.
Don't say that v0.6.0 is done.
```

## Stage 4 Report

_Pending._

---

# After These Stages
- Deep folders are readable, and the comparison has its full set: orange new, blue grew, pink gone.
- **V14 inherits** the map as it is here, and puts tabs above it.
- Residue goes here, not into tickets.
