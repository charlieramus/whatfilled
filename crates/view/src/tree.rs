use std::cmp::Reverse;
use std::ops::Range;

use whatfilled_arrivals::Sum;
use whatfilled_ntfs::{Entry, Listing};

use crate::Item;

/// The record of the drive's top folder.
const ROOT: u64 = 5;
/// The first records are NTFS's own.
const FIRST_NORMAL_RECORD: u64 = 24;

/// The nodes that are no entries of the list come after those that are.
const GROUPS: usize = 3;

/// Every file and folder in one row: each folder is followed by everything in it, largest first.
/// So a folder with everything in it is a range of this row, and so are its smallest files. Every
/// place in the row is called a node.
///
/// Files with several names are only in the folder of the first one, as in `whatfilled_arrivals`.
#[derive(Debug)]
pub(crate) struct Tree {
    /// The entry at each node, or a group: see [`Tree::item`].
    items: Vec<u32>,
    /// Where each node ends, with everything in it.
    ends: Vec<u32>,
    /// How many bytes and files come before each node, and the total at the end. The bytes of a
    /// damaged drive can be more than 64 bits can count.
    bytes_before: Vec<u128>,
    files_before: Vec<u32>,
    /// The node of each entry, and of each group.
    nodes: Vec<u32>,
    entries: usize,
}

impl Tree {
    pub fn new(listing: &Listing) -> Tree {
        // Every entry takes far more than 100 bytes, so there can't be 4 billion of them.
        let entries = listing.entries.len().min(u32::MAX as usize - GROUPS);
        let all = entries + GROUPS;
        let [drive, ntfs, unknown] = [entries, entries + 1, entries + 2].map(number);

        let parents: Vec<u32> = (listing.entries.iter().take(entries))
            .map(|entry| match folder_of(listing, entry) {
                Item::Drive => drive,
                Item::NtfsOwn => ntfs,
                Item::At(folder) if folder < entries => number(folder),
                Item::At(_) | Item::Unknown => unknown,
            })
            .chain([drive; GROUPS])
            .collect();

        // What is in each folder: one row of everything, and where each folder's part starts.
        let mut starts = vec![0_u32; all + 1];
        for &parent in &parents {
            if let Some(count) = starts.get_mut(parent as usize + 1) {
                *count += 1;
            }
        }
        // The drive itself is in nothing, but was counted as being in itself.
        if let Some(count) = starts.get_mut(drive as usize + 1) {
            *count -= 1;
        }
        let mut sum = 0;
        for start in &mut starts {
            sum += *start;
            *start = sum;
        }
        let mut next = starts.clone();
        let mut inside = vec![0_u32; all - 1];
        for (at, &parent) in parents.iter().enumerate() {
            if at == drive as usize {
                continue;
            }
            if let Some(place) = next.get_mut(parent as usize) {
                if let Some(slot) = inside.get_mut(*place as usize) {
                    *slot = number(at);
                }
                *place += 1;
            }
        }
        drop(next);
        let part = |folder: u32| {
            let start = starts
                .get(folder as usize)
                .map_or(0, |start| *start as usize);
            let end = starts
                .get(folder as usize + 1)
                .map_or(0, |end| *end as usize);
            start..end
        };

        // From the drive down, level by level, so that every folder comes before what is in it.
        let mut order = Vec::with_capacity(all);
        order.push(drive);
        let mut at = 0;
        while let Some(&folder) = order.get(at) {
            order.extend_from_slice(inside.get(part(folder)).unwrap_or_default());
            at += 1;
        }

        // From the bottom up: how much is in each, and how many nodes.
        let own = |at: u32| {
            let entry = listing.entries.get(at as usize);
            entry
                .filter(|entry| !entry.is_directory)
                .map(|file| file.on_disk)
        };
        let mut sizes: Vec<(u64, u32)> = (0..number(all))
            .map(|at| (own(at).unwrap_or(0), 1))
            .collect();
        for &at in order.iter().skip(1).rev() {
            let (bytes, count) = sizes.get(at as usize).copied().unwrap_or_default();
            let parent = parents
                .get(at as usize)
                .and_then(|&parent| sizes.get_mut(parent as usize));
            if let Some(parent) = parent {
                parent.0 = parent.0.saturating_add(bytes);
                parent.1 += count;
            }
        }
        let size = |at: u32| sizes.get(at as usize).copied().unwrap_or_default();

        // From the top down again: give each its place in the row.
        let mut tree = Tree {
            items: vec![drive; all],
            ends: vec![0; all],
            bytes_before: Vec::with_capacity(all + 1),
            files_before: Vec::with_capacity(all + 1),
            nodes: vec![0; all],
            entries,
        };
        for &folder in &order {
            let node = tree.nodes.get(folder as usize).copied().unwrap_or(0);
            if let Some(end) = tree.ends.get_mut(node as usize) {
                *end = node + size(folder).1;
            }
            if let Some(item) = tree.items.get_mut(node as usize) {
                *item = folder;
            }
            let children = inside.get_mut(part(folder)).unwrap_or_default();
            children.sort_unstable_by_key(|&at| (Reverse(size(at).0), at));
            let mut next = node + 1;
            for &mut child in children {
                if let Some(node) = tree.nodes.get_mut(child as usize) {
                    *node = next;
                }
                next += size(child).1;
            }
        }
        let (mut bytes, mut files) = (0, 0);
        for &at in &tree.items {
            tree.bytes_before.push(bytes);
            tree.files_before.push(files);
            if let Some(size) = own(at) {
                bytes += u128::from(size);
                files += 1;
            }
        }
        tree.bytes_before.push(bytes);
        tree.files_before.push(files);
        // The top folder is an empty node in the row. Who asks for it means the drive.
        for (node, entry) in tree.nodes.iter_mut().zip(&listing.entries) {
            if is_top(Some(entry)) {
                *node = 0;
            }
        }
        tree
    }

    pub fn node(&self, item: Item) -> Option<usize> {
        let at = match item {
            Item::Drive => self.entries,
            Item::NtfsOwn => self.entries + 1,
            Item::Unknown => self.entries + 2,
            Item::At(at) if at < self.entries => at,
            Item::At(_) => return None,
        };
        self.nodes.get(at).map(|&node| node as usize)
    }

    pub fn item(&self, node: usize) -> Item {
        let at = self.items.get(node).map_or(self.entries, |&at| at as usize);
        match at.checked_sub(self.entries) {
            None => Item::At(at),
            Some(0) => Item::Drive,
            Some(1) => Item::NtfsOwn,
            Some(_) => Item::Unknown,
        }
    }

    /// The end of a node, with everything in it. That is where the next one in the same folder is.
    pub fn end(&self, node: usize) -> usize {
        self.ends.get(node).map_or(node + 1, |&end| end as usize)
    }

    /// How many bytes and files these nodes have.
    pub fn exact(&self, nodes: Range<usize>) -> (u128, u64) {
        let bytes = |node: usize| self.bytes_before.get(node).copied().unwrap_or(0);
        let files = |node: usize| self.files_before.get(node).copied().unwrap_or(0);
        (
            bytes(nodes.end).saturating_sub(bytes(nodes.start)),
            u64::from(files(nodes.end).saturating_sub(files(nodes.start))),
        )
    }

    /// A node with everything in it.
    pub fn sum(&self, node: usize) -> Sum {
        let (bytes, files) = self.exact(node..self.end(node));
        sum(bytes, files)
    }

    /// The node of every entry, in the order of the list.
    pub fn nodes(&self) -> impl Iterator<Item = usize> {
        let nodes = self.nodes.iter().take(self.entries);
        nodes.map(|&node| node as usize)
    }
}

/// With the largest number if there are too many bytes, as when adding them one by one.
pub(crate) fn sum(bytes: u128, files: u64) -> Sum {
    Sum {
        files,
        bytes: u64::try_from(bytes).unwrap_or(u64::MAX),
    }
}

/// Only for numbers of nodes, which all fit: see [`Tree::new`].
fn number(at: usize) -> u32 {
    u32::try_from(at).unwrap_or(u32::MAX)
}

/// The folder or group that a file or folder is in, by its first name. For the top folder, this is the
/// drive, which it stands for.
pub(crate) fn folder_of(listing: &Listing, entry: &Entry) -> Item {
    let parent = entry.names.first().and_then(|name| name.parent);
    match parent.map(|at| (at, listing.entries.get(at))) {
        _ if is_ntfs_own(entry) => Item::NtfsOwn,
        Some((_, folder)) if is_top(folder) => Item::Drive,
        Some((at, Some(_))) => Item::At(at),
        _ if is_top(Some(entry)) => Item::Drive,
        _ => Item::Unknown,
    }
}

fn is_ntfs_own(entry: &Entry) -> bool {
    entry.reference.record < FIRST_NORMAL_RECORD && entry.reference.record != ROOT
}

/// Whether this is the top folder, which the drive itself stands for.
pub(crate) fn is_top(entry: Option<&Entry>) -> bool {
    entry.is_some_and(|entry| {
        let parent = entry.names.first().and_then(|name| name.parent);
        entry.reference.record == ROOT && entry.is_directory && parent.is_none()
    })
}
