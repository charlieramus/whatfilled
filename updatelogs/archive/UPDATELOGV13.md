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

**How much is gone from each block.** With a map, the answer to `compare` now has `gone_blocks` beside `blocks`: for each block, the bytes that are gone from that block itself, and not from one inside it. `View::own_sums_of` gives each folder's amount to its innermost block. It starts from `gone.folders`, so every gone file is counted, also the small ones, and on a map of the drive they add up to the total to the byte. Four cases that a test covers: a folder in the middle of a chain gives it to the chain's block, a folder that is empty now has no block and gives it to the one around it, a folder that is gone gives it to the nearest one still there, and what is outside of this map is left out.

**On the map.** `markGone` puts a dashed edge around each of these blocks, 3 pixels thick, and thinner in very small ones. The edges lie above all blocks, in a layer of their own, so they can be seen however thin the block's own border is, and the orange part keeps its height. Between the dashes is the colour of the page, so they show on orange too. Beside the name, where there is room: "Downloads · 1.2 GB gone". The details of a block say all that is gone from it, with everything inside: "1.2 GB gone from it."

**What the key says,** only in the comparison: "New or grown since 15:45" with orange, and "Gone" with the dashed edge. The folder that fills the map has no edge, so what is gone from it stands there: "Gone, 1.2 GB from Downloads itself".

**The colours.** Contrast with the page, a quiet block and an open folder, and the distance from orange and blue (OKLab × 100), as seen normally and with protanopia, deuteranopia and tritanopia (Machado 2009, complete):

| | Pink | Contrast | From orange | From blue |
|---|---|---|---|---|
| Light | `#c2186b` | 5.8, 4.7, 5.2 | 22, 24, 20, 14 | 30, 22, 19, 33 |
| Dark | `#ffa3da` | 9.7, 6.7, 8.5 | 23, 26, 22, 18 | 28, 15, 25, 27 |
| More contrast, light | `#7d0a4a` | 10.4, 8.4, 9.4 | 22, 22, 22, 18 | 23, 17, 15, 24 |
| More contrast, dark | `#ffc2dd` | 11.8, 8.2, 10.4 | 18, 21, 18, 18 | 18, 9, 17, 22 |
| Contrast themes | `VisitedText` | Windows' own | | |

The weakest is 9, against blue in the last one, and the two are never on the map at the same time. In a light contrast theme, `VisitedText` can be nearly the same blue as what is new. The dashes and the words tell them apart there.

**The rows under "Gone"** lead to the map now, in both lists: to the folder, or to the nearest one that is still there, for a file whose folder is gone too. For what was directly on the drive, that is the drive: its `item` was the top folder before, which has no name on the page. The text says now: "What is gone takes no space, so the map only marks the folder it was in, with a dashed edge. A click on a row leads there."

**What grew stays orange.** The end of this log says "orange new, blue grew, pink gone", but no stage asks for that, and `docs/design.md` has new and grown in orange on purpose, because both filled the drive. Nothing was changed there. That sentence needs a word from Charlie.

**Tests:** 1 new one in `ask.rs` for the cases above, 1 in `page.test.mjs`, more in the chain test of `view.rs`, and in the browser test the edges, the key, the rows, a gone folder's row, and that nothing pink is left in "What arrived, by date". The test that these rows can't be clicked is gone, because now they can.

**Checked:** fmt, clippy and all tests in both workspaces (195 and 33), the WebAssembly build, the demo build (158,613 bytes as a download), 31 tests with `node --test`, and the browser test in Chrome 159 (12 parts). Looked at in light, dark, more contrast, both forced colours and at 360 pixels.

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

**The timing found a problem in Stage 1, and it is fixed.** With thin borders, folders of a few pixels had room for blocks. On the made-up drive with 2 million files, the map went from 2,439 to 7,753 blocks, and one step of the slider from about 11 to 28 ms until it was painted, at worst 68. Now a folder with less than 20 by 20 pixels inside stays closed, as one block (`SMALLEST_OPEN` in `layout.rs`, with a test). That was measured with 200, 300, 400, 600 and 900 square pixels. 400 is the first that brings the number of blocks back to about what it was.

**Before this log and now,** at 1200 × 456, the median (and the longest) of two runs in Chrome 159:

| | Demo's disk | 2 million files |
|---|---|---|
| Blocks | 730 → 894 | 2,439 → 2,695 |
| Area left for files | 71.4% → 76.7% | 20.1% → 53.9% |
| The question `map` | 0.2 → 0.3 ms | 10.4 → 11.7 ms |
| Its answer | 77 → 104 KB | 267 → 331 KB |
| Drawing the whole map | 11 → 13 ms (38 → 19) | 37 → 43 ms (55 → 71) |
| The question `light` | below 0.1 ms, both | 0.2 ms, both |
| One step of the slider until it is painted | 7.1 → 7.0 ms (12 → 12) | 10.3 → 10.2 ms (19 → 19) |

The slider is as quick as it was. A new map is a few milliseconds slower. The numbers of blocks and areas in the reports of Stages 1 and 2 are from before this fix. At 320 × 352, the demo's map has 316 blocks and 67.5% for files now. The paths of 12 folders did not change.

**Documents.** `docs/design.md` has the borders by depth, the chains, and pink with its dashes as the third job of a colour. The rule that rows under "Gone" are no buttons is replaced. `README.md` and `LIMITS.md` have nothing that is no longer true, so they stay as they are. `NOW.md` has V13 in the table and under "New for v0.6.0, not released yet", and V14 is next. The demo's two pictures still show the old borders, and are made again in V15. That is in `NOW.md` too.

**Checked, all green here:** fmt, clippy, `cargo deny check` and all tests in both workspaces (196 and 33), the WebAssembly build, the demo build (158,694 bytes as a download), 31 tests with `node --test`, and the browser test in Chrome 159 (12 parts).

**Not done:** Firefox and Linux were not tried here, CI does that. CI and fuzzing run on the push of this commit, so their result can't stand here: it is in the message of the merge. The window itself was not started, and C: was not read with the new map. No real screen reader was tried. v0.6.0 is not done.

---

# After These Stages
- Deep folders are readable, and the comparison has its full set: orange new, blue grew, pink gone.
- **V14 inherits** the map as it is here, and puts tabs above it.
- Residue goes here, not into tickets.
- **What grew: orange or blue?** The first line here says blue, `docs/design.md` and the page say orange, together with what is new. No stage asked for a change, so nothing changed. For Charlie to decide.
- Drawing a whole new map takes a few milliseconds more than before, because more of it is blocks. Not a ticket: it happens after a click, and not at the steps of the slider.
