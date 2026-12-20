# How the page looks

Charlie chose this look, "Daylight", over a second one ("Floor plan", with outlines, violet and the lists beside the map) on 2026-12-19. The page is in `ui/page`, for the demo and the window.

**In this order:** the answer as one large sentence, in how many files and how full the drive is, as one line, the biggest day, the map over the full width, the details of the chosen block, the slider, the two answers as lists, with the kinds of files at the top of what arrived, and the button that shows them as text.

**Colour has two jobs, and no others:**

| | Light | Dark | Also |
|---|---|---|---|
| Arrived | `#f47230` | `#e76624` | Filled. The height of the fill is the part that arrived |
| May have grown | `#257de0` | `#338ced` | Always stripes and a border, so that colour is not needed to tell them apart |

Everything else is grey, white or near black. The pair was checked for the common kinds of colour blindness. The orange has less contrast with white than a mark should have (2.9 to 1, not 3), so it never carries anything alone: the sizes are there as text, and the lists have the same answer. The colours are darker if Windows asks for more contrast, and Windows' own in its contrast themes.

**Before the answer** the window (`ui/page/start.js`) has two more screens: the drives, with C: first and a reason beside each one that can't be read, and how far the reading is. An error is in a box above the drives, with what to do next. The admin prompt is announced on the first screen, with the words that Windows will use.

**Type:** the font of Windows, Segoe UI, and the system's own font elsewhere. Nothing is downloaded.

**Rules**
- Flat: no gradients, shadows or animation.
- The two answers never share a number, a list or a colour.
- How full the drive is stands in the line under the answer, without a bar, a colour or a warning. It is about now and not about the period, so the words keep the two apart: "In 611 files on C:, which has 99.5 GB free of 500.0 GB." If Windows doesn't know it, that part is left out. The line at the bottom counts all files. The two don't add up exactly, so they are never side by side.
- Words and numbers are the same as in the command. `crates/cli/tests/words.txt` has examples that both are tested with.
- Names from the drive are only ever put in as text.
- What a well-known file or folder is stands below its path in small grey letters, and never instead of the path.
- What can be clicked inside of text, such as the biggest day, a folder above the map or a path in a list, is a button that looks like a link: underlined, without a border, and in the colour of the text.
- A line that can be empty keeps its space, so that the map doesn't move. The biggest day stands with what arrived, and never after what may have grown.
- A row of a list does what the map does: a folder fills the map, and a file is chosen in its folder. Rows have no buttons of their own, because the details are the one place for actions.
- Who comes from a row gets "Back to the list" in the details, after everything else there. It leads to the same row at the same height, and is only there while that row is, and the map still shows its folder.
- A file that is too small for a block has details like any other. The map marks the block with the many small files, and the details say so.
- "Folders" and "Files" are two views of one total. They are never side by side, and the total stands above both.
- The kinds of files stand inside "Arrived", between its total and the lists, because they are that total told in another way. "May have grown" has none. Each has its size, its words, and a flat bar for its share on a grey track. They are told apart by words and length, and never by new colours.
- A kind is a button that stays pressed, in the colours of any pressed button. It lights only its files on the map, and no number anywhere else changes.
- The key above the map always says what orange means: "Arrived", or the one kind that is lit, how much that is, and the way back. With a kind chosen, this part looks like the pressed button that did it, because the whole map is about that kind then, and the map says "lit" and not "arrived", and the details say both.
- The page only scrolls by itself after a click on a row, on a kind, or on "Back to the list", and never moves another page around it.
- The box with the answer as text is the only thing that opens over the page. It is flat, with a border and no shadow. Its text has letters of equal width, because it has columns, and long lines go on in the next one, so that everything can be read before it is copied.
- The map is a picture. Whatever it says, the lists or the details say too.
- It has to work at 360 pixels, at 200% zoom, and with the keyboard alone.
