use std::collections::VecDeque;
use std::ops::Range;

use whatfilled_arrivals::{Dated, Sum};
use whatfilled_ntfs::Listing;

use crate::Item;
use crate::tree::{Tree, sum};

/// Blocks with a smaller area than this, in square pixels, are hard to see and to click. They are
/// put together in one.
pub const SMALLEST: f64 = 40.0;
/// A folder with less room inside than this, in square pixels, is one block: 20 by 20. What is in it
/// would only be specks, and on a large drive there would be thousands, which the page has to draw at
/// every step of the slider.
pub const SMALLEST_OPEN: f64 = 400.0;
/// No screen is larger, in pixels. A larger canvas would only make more blocks.
const LARGEST_SIDE: f64 = 16_384.0;
/// Edges get thinner from folder to folder, towards this, in pixels. They never quite reach it.
const HAIRLINE: f64 = 0.5;
/// What is left of the edge at each level, above the hairline, and of the height for a name.
const NEXT_EDGE: f64 = 0.6;
const NEXT_TITLE: f64 = 0.93;
/// A name needs to be readable, so this much of its height is always left.
const LEAST_TITLE: f64 = 0.8;

/// What there is to draw on, in pixels. The title and the edge are those of the folders at the first
/// level, directly in the folder that fills the canvas. Deeper ones have less of both.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Canvas {
    pub width: f64,
    pub height: f64,
    /// The height to keep free for a name at the top of each folder, where there is room.
    pub title: f64,
    /// The space to keep free between a folder's edge and what is in it.
    pub edge: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    File(usize),
    /// Either with blocks inside it, or too small to show them.
    Folder(Item),
    /// All files and folders of one folder that are too small to see.
    Small,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    /// For a chain, the last folder of it.
    pub kind: Kind,
    /// The folders above that one, from the top down, if this block is a chain: folders that have
    /// nothing with any bytes in them but the next one. They have no blocks of their own.
    pub chain: Vec<Item>,
    pub rect: Rect,
    /// The block of the folder that this one is in. Only the first block has none. It always comes
    /// before this one, so drawing them in order works.
    pub inside: Option<usize>,
    /// Space on the disk, and the number of files. For a chain, with the empty files on the way.
    pub sum: Sum,
    /// The space between the edge of a folder and what is in it. A file has the same as a folder
    /// beside it.
    pub edge: f64,
    /// The height that a folder keeps free for its name, above what is in it. 0 if there is no room.
    pub title: f64,
    /// The bytes, even if they are more than `sum` can count.
    exact: u128,
}

/// The blocks for one folder and one size of the canvas.
#[derive(Debug, Clone)]
pub struct Layout {
    /// The first one is the folder itself.
    pub blocks: Vec<Block>,
    /// The innermost block that each entry of the list is in, or [`NOWHERE`].
    block_of: Vec<u32>,
}

const NOWHERE: u32 = u32::MAX;

/// What a period lights up in one block.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Light {
    /// Never more than the block itself has.
    pub arrived: Sum,
    /// Whether a large file in it may have grown. How much can't be known.
    pub may_have_grown: bool,
}

/// A block that has no place yet.
struct Piece {
    kind: Kind,
    nodes: Range<usize>,
    bytes: u128,
    area: f64,
}

impl Layout {
    pub(crate) fn new(
        listing: &Listing,
        tree: &Tree,
        folder: Item,
        canvas: Canvas,
    ) -> Option<Layout> {
        let first = tree.node(folder)?;
        let kind = kind(listing, tree, first);
        if !matches!(kind, Kind::Folder(_)) {
            return None;
        }
        let side = |length: f64| {
            if length.is_nan() {
                0.0
            } else {
                length.clamp(0.0, LARGEST_SIDE)
            }
        };
        let all = first..tree.end(first);
        let whole = Rect {
            x: 0.0,
            y: 0.0,
            width: side(canvas.width),
            height: side(canvas.height),
        };
        let mut blocks = Vec::new();
        // For every node of this folder, the innermost block that it is in.
        let mut innermost = vec![NOWHERE; all.len()];
        let mut add = |kind, chain, nodes: Range<usize>, rect, inside, border: Border| {
            let (bytes, files) = tree.exact(nodes.clone());
            let here = nodes.start.saturating_sub(first)..nodes.end.saturating_sub(first);
            if let Some(nodes) = innermost.get_mut(here) {
                nodes.fill(u32::try_from(blocks.len()).unwrap_or(NOWHERE));
            }
            blocks.push(Block {
                kind,
                chain,
                rect,
                inside,
                sum: sum(bytes, files),
                edge: border.edge,
                title: border.title,
                exact: bytes,
            });
            blocks.len() - 1
        };

        let (title, edge) = (side(canvas.title), side(canvas.edge));
        add(
            kind,
            Vec::new(),
            all.clone(),
            whole,
            None,
            Border::default(),
        );
        // With the room inside each folder, and the level of what is in it.
        let mut folders = VecDeque::from([(0, all, whole, 0)]);
        while let Some((block, nodes, rect, level)) = folders.pop_front() {
            let is_first = block == 0;
            if !is_first && rect.width * rect.height < SMALLEST_OPEN {
                continue;
            }
            let pieces = pieces(listing, tree, nodes, rect.width * rect.height);
            // A block that says "small files" and fills its whole folder would say nothing new.
            if !is_first
                && matches!(
                    pieces.as_slice(),
                    [Piece {
                        kind: Kind::Small,
                        ..
                    }]
                )
            {
                continue;
            }
            place(&pieces, rect, |piece, rect| {
                let is_folder = matches!(piece.kind, Kind::Folder(_));
                let title = if is_folder { title } else { 0.0 };
                let border = Border::new(rect, title, edge, level);
                let (mut kind, mut nodes) = (piece.kind, piece.nodes.clone());
                let mut chain = Vec::new();
                while let Kind::Folder(folder) = kind
                    && let Some(next) = only_folder(listing, tree, nodes.start)
                {
                    chain.push(folder);
                    kind = Kind::Folder(tree.item(next));
                    nodes = next..tree.end(next);
                }
                let at = add(kind, chain, piece.nodes.clone(), rect, Some(block), border);
                if is_folder {
                    folders.push_back((at, nodes, border.inner(rect), level + 1));
                }
            });
        }

        let block_of = tree.nodes().map(|node| {
            let here = node.checked_sub(first).and_then(|node| innermost.get(node));
            here.copied().unwrap_or(NOWHERE)
        });
        let block_of = block_of.collect();
        Some(Layout { blocks, block_of })
    }

    /// `files` are all files of the drive that arrived before, in and after the period.
    pub(crate) fn light(&self, files: [&[Dated]; 3], grown: &[usize]) -> Vec<Light> {
        // Counting the files that are not in the period is as good, so never count more than half.
        let [before, inside, after] = files;
        let count_others = inside.len() > before.len() + after.len();
        let counted = if count_others {
            [before, after]
        } else {
            [inside, &[]]
        };
        let files = counted.into_iter().flatten();
        let sums = self.add_up(files.map(|file| (file.at(), file.bytes)));
        let mut marks = vec![false; self.blocks.len()];
        for &file in grown {
            if let Some(mark) = marks.get_mut(self.block_of(file)) {
                *mark = true;
            }
        }

        // From each block to the folder that it is in. Those come first, so this goes backwards.
        for (at, block) in self.blocks.iter().enumerate().rev() {
            let Some(folder) = block.inside else { continue };
            if marks.get(at) == Some(&true)
                && let Some(mark) = marks.get_mut(folder)
            {
                *mark = true;
            }
        }
        (self.blocks.iter().zip(sums).zip(marks))
            .map(|((block, (bytes, files)), may_have_grown)| Light {
                arrived: if count_others {
                    sum(
                        block.exact.saturating_sub(bytes),
                        block.sum.files.saturating_sub(files),
                    )
                } else {
                    sum(bytes, files)
                },
                may_have_grown,
            })
            .collect()
    }

    /// How much of these files is in each block. Every one is counted, because the shortcut of
    /// [`Self::light`] is only right for all files of a period.
    pub(crate) fn sums<'a>(&self, files: impl Iterator<Item = &'a Dated>) -> Vec<Sum> {
        self.sums_of(files.map(|file| (file.at(), file.bytes)))
    }

    /// The same for any bytes of any files: each is a position in [`Listing::entries`] and some bytes.
    pub(crate) fn sums_of(&self, files: impl Iterator<Item = (usize, u64)>) -> Vec<Sum> {
        let sums = self.add_up(files).into_iter();
        sums.map(|(bytes, files)| sum(bytes, files)).collect()
    }

    /// The bytes of each part of each block, with everything inside it. Each file is a position in
    /// [`Listing::entries`], the number of its part, and some bytes.
    pub(crate) fn parts_of<const PARTS: usize>(
        &self,
        files: impl Iterator<Item = (usize, usize, u64)>,
    ) -> Vec<[u64; PARTS]> {
        let mut parts = vec![[0_u128; PARTS]; self.blocks.len()];
        for (at, part, bytes) in files {
            let block = parts.get_mut(self.block_of(at));
            if let Some(sum) = block.and_then(|block| block.get_mut(part)) {
                *sum += u128::from(bytes);
            }
        }
        // From each block to the folder that it is in. Those come first, so this goes backwards.
        for (at, block) in self.blocks.iter().enumerate().rev() {
            let Some(folder) = block.inside else { continue };
            let own = parts.get(at).copied().unwrap_or([0; PARTS]);
            for (sum, bytes) in parts.get_mut(folder).into_iter().flatten().zip(own) {
                *sum += bytes;
            }
        }
        let parts = parts.into_iter();
        parts
            .map(|block| block.map(|bytes| sum(bytes, 0).bytes))
            .collect()
    }

    /// How many of these bytes belong to each block itself, and not to a block inside it. Each goes
    /// to the innermost block of a file or folder. What is not on this map is left out.
    pub(crate) fn own_sums_of(&self, items: impl Iterator<Item = (Item, u64)>) -> Vec<u64> {
        let items = items.map(|(item, bytes)| {
            let block = match item {
                Item::At(at) => self.block_of(at),
                // These are never inside a chain, so only a block of their own has them.
                item => {
                    let mut blocks = self.blocks.iter();
                    let own = blocks.position(|block| block.kind == Kind::Folder(item));
                    own.unwrap_or(NOWHERE as usize)
                }
            };
            (block, bytes)
        });
        let sums = self.count(items).into_iter();
        sums.map(|(bytes, files)| sum(bytes, files).bytes).collect()
    }

    /// The bytes and the number of what is in each of these blocks, without what is inside it.
    fn count(&self, items: impl Iterator<Item = (usize, u64)>) -> Vec<(u128, u64)> {
        let mut sums = vec![(0_u128, 0_u64); self.blocks.len()];
        for (block, bytes) in items {
            if let Some(sum) = sums.get_mut(block) {
                sum.0 += u128::from(bytes);
                sum.1 += 1;
            }
        }
        sums
    }

    /// The bytes and the number of these files in each block, with everything inside it.
    fn add_up(&self, files: impl Iterator<Item = (usize, u64)>) -> Vec<(u128, u64)> {
        let mut sums = self.count(files.map(|(at, bytes)| (self.block_of(at), bytes)));
        // From each block to the folder that it is in. Those come first, so this goes backwards.
        for (at, block) in self.blocks.iter().enumerate().rev() {
            let Some(folder) = block.inside else { continue };
            let (bytes, files) = sums.get(at).copied().unwrap_or_default();
            if let Some(sum) = sums.get_mut(folder) {
                *sum = (sum.0 + bytes, sum.1 + files);
            }
        }
        sums
    }

    fn block_of(&self, at: usize) -> usize {
        self.block_of.get(at).map_or(NOWHERE, |&block| block) as usize
    }
}

fn kind(listing: &Listing, tree: &Tree, node: usize) -> Kind {
    match tree.item(node) {
        Item::At(at)
            if !listing
                .entries
                .get(at)
                .is_some_and(|entry| entry.is_directory) =>
        {
            Kind::File(at)
        }
        item => Kind::Folder(item),
    }
}

/// The one folder that has all bytes of this one, if it is so. Empty files and folders beside it don't
/// count. Not for the drive and the two groups: they are no folders with a name.
pub(crate) fn only_folder(listing: &Listing, tree: &Tree, folder: usize) -> Option<usize> {
    let Kind::Folder(Item::At(_)) = kind(listing, tree, folder) else {
        return None;
    };
    // The largest is always the first.
    let (end, next) = (tree.end(folder), folder + 1);
    if next >= end || !matches!(kind(listing, tree, next), Kind::Folder(_)) {
        return None;
    }
    let (all, _) = tree.exact(folder..end);
    let (bytes, _) = tree.exact(next..tree.end(next));
    (bytes > 0 && bytes == all).then_some(next)
}

/// What a folder's block keeps free around what is in it.
#[derive(Debug, Clone, Copy, Default)]
struct Border {
    title: f64,
    edge: f64,
}

impl Border {
    /// `title` and `edge` are those of level 0. Each level has less, so that what is deep inside many
    /// folders still has room.
    fn new(rect: Rect, title: f64, edge: f64, level: i32) -> Border {
        let hairline = edge.min(HAIRLINE);
        let edge = hairline + (edge - hairline) * NEXT_EDGE.powi(level);
        let height = title * NEXT_TITLE.powi(level).max(LEAST_TITLE);
        // A third of the block's height at most, and less at each level: many names above each other
        // would leave no room for the files.
        let has_room =
            rect.height >= (3.0 + f64::from(level)) * height && rect.width >= 2.8 * title;
        Border {
            title: if has_room { height } else { 0.0 },
            edge,
        }
    }

    /// The room inside.
    fn inner(self, rect: Rect) -> Rect {
        let Border { title, edge } = self;
        Rect {
            x: rect.x + edge,
            y: rect.y + edge + title,
            width: (rect.width - 2.0 * edge).max(0.0),
            height: (rect.height - 2.0 * edge - title).max(0.0),
        }
    }
}

/// Divides the folder at the first of these nodes into blocks, largest first. Empty files have no
/// block of their own, but count as files of the folder.
fn pieces(listing: &Listing, tree: &Tree, nodes: Range<usize>, area: f64) -> Vec<Piece> {
    let (total, _) = tree.exact(nodes.clone());
    if total == 0 || area < SMALLEST {
        return Vec::new();
    }
    let piece = |kind, nodes: Range<usize>| {
        let (bytes, _) = tree.exact(nodes.clone());
        let area = bytes as f64 / total as f64 * area;
        Piece {
            kind,
            nodes,
            bytes,
            area,
        }
    };
    let mut pieces = Vec::new();
    let mut at = nodes.start + 1;
    while at < nodes.end {
        let next = piece(kind(listing, tree, at), at..tree.end(at));
        if next.area < SMALLEST {
            break;
        }
        at = next.nodes.end;
        pieces.push(next);
    }
    // They are sorted by size, so all others are too small as well.
    let mut rest = piece(Kind::Small, at..nodes.end);
    let next = piece(kind(listing, tree, at), at..tree.end(at).min(nodes.end));
    if next.bytes == rest.bytes {
        rest = next; // The only one with any bytes, so it can stay what it is.
    }
    if rest.bytes > 0 {
        let place = pieces.partition_point(|piece| piece.area >= rest.area);
        pieces.insert(place, rest);
    }
    pieces
}

/// Fills `rect` with the pieces, in rows along its shorter side. A row takes more pieces for as long
/// as that makes them more like squares ("Squarified Treemaps", Bruls and others, 2000).
fn place(pieces: &[Piece], mut rect: Rect, mut found: impl FnMut(&Piece, Rect)) {
    let mut rest = pieces;
    while let Some(largest) = rest.first() {
        let side = rect.width.min(rect.height);
        // How long the longest piece of a row is, compared with its width.
        let worst = |area: f64, smallest: f64| {
            let depth = area / side;
            (largest.area / depth / depth).max(depth * depth / smallest)
        };
        let mut count = 1;
        let mut area = largest.area;
        for next in rest.iter().skip(1) {
            let last = rest.get(count - 1).map_or(0.0, |piece| piece.area);
            if worst(area + next.area, next.area) > worst(area, last) {
                break;
            }
            area += next.area;
            count += 1;
        }
        let (row, others) = rest.split_at(count);
        rest = others;

        let is_wide = rect.width >= rect.height;
        let room = if is_wide { rect.width } else { rect.height };
        // Rounding must not leave a gap, or go past the edge.
        let depth = if rest.is_empty() {
            room
        } else {
            (area / side).min(room)
        };
        let mut along = 0.0;
        for (at, piece) in row.iter().enumerate() {
            let length = if at + 1 == row.len() {
                (side - along).max(0.0)
            } else {
                (piece.area / area * side).min(side - along)
            };
            found(
                piece,
                if is_wide {
                    Rect {
                        x: rect.x,
                        y: rect.y + along,
                        width: depth,
                        height: length,
                    }
                } else {
                    Rect {
                        x: rect.x + along,
                        y: rect.y,
                        width: length,
                        height: depth,
                    }
                },
            );
            along += length;
        }
        if is_wide {
            rect.x += depth;
            rect.width -= depth;
        } else {
            rect.y += depth;
            rect.height -= depth;
        }
    }
}
