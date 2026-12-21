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

**Edges and names get smaller with each level.** `Border` in `crates/view/src/layout.rs` replaces `inner()`. The first level has the edge and the name of the canvas, as before: 3 and 20 pixels. Then the edge goes towards a hairline of 0.5 pixels, which it never quite reaches (3, 2, 1.4, 1.04, ...). The strip for the name shrinks to 80% at the fourth level and stays there, because the letters keep their size and 16 pixels is the least that they need. A folder has a strip only if it is 3 times as high as that, plus once more for each level, so many names above each other can't take all of the height. It has to be 2.8 times as wide as the first strip is high, or 56 pixels, which is what `map.js` asked for before. Until now, folders between 40 and 56 pixels kept a strip free and had no name in it.

**One set of rules.** Each block has its `edge` and `title` in the answer to `map`. The page draws by them: the line around a block is a quarter of its edge, the corners are as round as the edge is thick, and an open folder has a name exactly if the layout kept a strip for it. At the first level that is what `page.css` said before: 0.75 and 3 pixels. A browser draws at least one of the screen's own pixels, so neighbours always have a line between them.

**Before and after,** with an edge of 3 and a name of 20 pixels:

| | Area left for files | Blocks |
|---|---|---|
| Demo's disk, 1200 × 456 | 71.4% → 76.3% | 730 → 980 |
| Demo's disk, 320 × 352 | 53.2% → 65.0% | 267 → 309 |
| 12 folders deep with a file beside each, 1200 × 456 | 30.1% → 50.0% | 85 → 85 |
| The same, 320 × 352 | 9.2% → 46.2% | 78 → 85 |

**Tests:** 1 new one in `crates/view/tests/view.rs`, `borders_shrink_with_depth`: the first level has all of it, no level has more than the one above, the deepest file has more room than equal borders would leave, deep folders on a low map have no name, everything stays inside its folder, and a folder that is opened starts again. The canvases that make no sense check the new numbers too. `ui/demo/tests/answers.json` was written again: only the maps changed, by the new `edge`.

**Checked:** fmt, clippy and all tests in both workspaces (194 and 31), the WebAssembly build, the demo build (156,900 bytes as a download), 29 tests with `node --test`, and the browser test in Chrome 159. Looked at in light, dark, forced colours (light and dark) and more contrast at 1280 pixels, and at 360 pixels, where nothing is wider than the page. Neighbouring folders can be told apart in all of them. In forced colours, many small deep folders beside each other look heavy, because each line there is a full pixel of grey. That was so before too. Firefox was not tried here: CI does that.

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

**The layout makes the chains.** Before a folder gets its block, `Layout::new` goes on for as long as `only_folder` finds one folder in it that has all of its bytes. The block is the last folder. Its `chain` has the ones above it, and it has one border, however long the chain is. All nodes of the chain belong to the block in `block_of`, also empty files beside the way. The drive and the two groups ("files that NTFS keeps for itself", "files whose folder could not be found") are never a part of a chain, because they are no folders with a name. A folder that fills the map isn't either, so a folder in the middle of a chain can still be opened, and shows the rest of the chain as one block.

**The name.** The bridge gives the names above the last one as `chain`, if there is room for any name. `chainName` in `map.js` puts "›" between them and leaves out the first ones if they don't fit: "… › Local". It keeps room for how much arrived, on the same line, because that says more than where the chain starts. The last name always stays.

**What leads to a block:**
- A click, or Enter and "Go into this folder", goes to the last folder, and the trail has all of them, each with its own button.
- **Escape was the one that got stuck,** or nearly: it would have stopped at every folder of the chain, each with a map of one block. The steps in the answer to `details` now have `leads_on` for folders with nothing else in them, and `leave()` in `page.js` skips those.
- A row that leads to the end of a chain or to its middle opens that folder, as before. The mark, the details, the arrow keys and the light needed no change.

**On the demo's disk,** "Users › alex", "AppData › Local" and "SoftwareDistribution › Download" are chains. After Stage 1 and now, for files: 76.3% → 76.6% at 1200 × 456 (980 → 917 blocks), and 65.0% → 67.4% at 320 × 352 (309 → 318). A path of 12 folders with nothing beside them: 29.7% before this log, 93.8% now.

**For a screen reader:** the map is one `application` with a label, and what is chosen is read from the details, which are a `status`. In Chrome's accessibility tree, the chain says there: "C:\Users\alex, 165.6 GB in 2,633 files, 56.2 GB arrived in the last 7 days. A large file in it may have grown. Go into this folder". That is the whole path, never shortened, and without "›". The names on the blocks are in the tree too, as "Users › alex · 56.2 GB arrived", but nothing there can have the focus. No real screen reader was tried.

**Tests,** 4 new ones. In `view.rs`: chains of 1, 2 and 12 with and without empty files beside them, one that ends at a tiny file, the drive's own top folder, empty folders, and opening each folder of a chain. In `ask.rs`: the names and `leads_on`. In `page.test.mjs`: the shortening. In the browser test: a chain by mouse and by keyboard, its middle, and a row that leads to the end of one. `folders_thousands_deep` expected 20,002 blocks for 20,000 folders with nothing beside them, and now has 3.

**Checked:** fmt, clippy and all tests in both workspaces (195 and 32), the WebAssembly build, the demo build (157,934 bytes as a download), 30 tests with `node --test`, and the browser test in Chrome 159 (12 parts). Looked at in light, dark, forced colours and at 360 pixels.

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
