//! Works out everything that WhatFilled's page draws, so that the page itself only has to draw:
//!
//! - [`View::timeline`]: how much arrived on each day.
//! - [`View::layout`]: the blocks of a treemap. They stay where they are while the period changes.
//! - [`View::light`]: how much of each block arrived in a period.
//! - [`View::details`]: more about one block, and the folders that lead to it.
//! - [`View::light_of`]: the same as the light of a block, for a file that is too small for one.
//! - [`View::sums_of`]: any amounts of any files in each block, such as what changed since a first
//!   reading.
//! - [`View::ages`]: how much of each block has not changed for how long.
//! - [`View::downloaded`]: how much of each block is marked as downloaded.
//! - [`View::own_sums_of`]: amounts that belong to a folder and to no file, such as what is gone.
//!
//! The two answers come from `whatfilled_arrivals` and are passed on unchanged. They stay apart here
//! too: what may have grown is only ever a mark on a block, and never a size.
//!
//! All dates count 100 ns units since 1601, in UTC, as NTFS does.

#![forbid(unsafe_code)]
// What is on the drive and what the page asks are untrusted input, so library code must return
// errors, not panic. Tests are exempt: see clippy.toml.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable
)]

mod layout;
mod tree;

use whatfilled_arrivals::{
    Age, Ages, Arrived, ByDate, Category, Downloaded, Grown, Period, Sum, arrived_on, downloaded,
};
use whatfilled_ntfs::Listing;

pub use layout::{Block, Canvas, Kind, Layout, Light, Rect, SMALLEST, SMALLEST_OPEN};
use tree::{Tree, folder_of, is_top};

/// Something on the drive that can be asked about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Item {
    /// The whole drive.
    Drive,
    /// Files that NTFS keeps for itself, such as `$MFT`. Windows hides them.
    NtfsOwn,
    /// Files whose folder could not be found.
    Unknown,
    /// A file or folder, by its position in [`Listing::entries`].
    At(usize),
}

/// A list of files, prepared so that questions about it are answered quickly.
#[derive(Debug)]
pub struct View {
    listing: Listing,
    by_date: ByDate,
    tree: Tree,
}

/// What arrived, day by day.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Timeline {
    /// Before the first day.
    pub earlier: Sum,
    pub days: Vec<Sum>,
}

/// More about one [`Item`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Details {
    /// Without a drive letter. A file with several names has one for each. Empty for the drive and
    /// the two groups that are no real folders.
    pub paths: Vec<String>,
    /// What it is in, from the drive down. It goes by the first name, as the map does. Empty for the
    /// drive.
    pub folders: Vec<Item>,
    pub is_folder: bool,
    /// Space on the disk, with everything in it, and the number of files. A file itself is one.
    pub sum: Sum,
    /// `None` where there is no such date.
    pub dates: Option<Dates>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dates {
    pub arrived: u64,
    /// The last change. For a folder, that is when something was last added to it, removed from it
    /// or renamed in it.
    pub modified: u64,
}

impl View {
    /// `listing` must be as the parser or the helper's reader makes it: no folder is inside itself.
    pub fn new(listing: Listing) -> View {
        View {
            by_date: ByDate::new(&listing),
            tree: Tree::new(&listing),
            listing,
        }
    }

    pub fn listing(&self) -> &Listing {
        &self.listing
    }

    /// `days` holds the moment at which each day starts, in order. A day ends where the next one
    /// starts, and the last one ends `now`.
    pub fn timeline(&self, days: &[u64], now: u64) -> Timeline {
        let between = |from, until| self.by_date.total(Period { from, until, now });
        let before = |day: u64| day.checked_sub(1);
        let ends = days.iter().skip(1).map(|&next| before(next));
        let ends = ends.chain([Some(now)]);
        Timeline {
            earlier: match days.first() {
                Some(&first) => before(first).map_or(Sum::default(), |until| between(0, until)),
                None => between(0, now),
            },
            days: days
                .iter()
                .zip(ends)
                .map(|(&from, until)| until.map_or(Sum::default(), |until| between(from, until)))
                .collect(),
        }
    }

    /// The blocks to draw for a folder and everything in it. `None` if this is not a folder.
    pub fn layout(&self, folder: Item, canvas: Canvas) -> Option<Layout> {
        Layout::new(&self.listing, &self.tree, folder, canvas)
    }

    /// What arrived in each block of `layout`, which must come from this view.
    pub fn light(&self, layout: &Layout, period: Period) -> Vec<Light> {
        let grown = self.may_have_grown(period);
        layout.light(self.by_date.split(period), &grown.files)
    }

    /// What arrived of one kind: on the whole drive, and in each block of `layout`, which must come
    /// from this view.
    pub fn light_of_category(
        &self,
        layout: &Layout,
        period: Period,
        category: Category,
    ) -> (Sum, Vec<Sum>) {
        let [_, inside, _] = self.by_date.split(period);
        let files = inside.iter().filter(|file| file.category == category);
        let mut total = Sum::default();
        let blocks = layout.sums(files.inspect(|file| total.add(file.bytes)));
        (total, blocks)
    }

    /// How many of these bytes are in each block of `layout`, which must come from this view. Each
    /// is a file, as a position in [`Listing::entries`], and some bytes, such as how much it grew.
    pub fn sums_of(&self, layout: &Layout, files: impl Iterator<Item = (usize, u64)>) -> Vec<Sum> {
        layout.sums_of(files)
    }

    /// For how long the files on the whole drive have not changed, and how many bytes of each step are
    /// in each block of `layout`, which must come from this view. The steps are in the order of
    /// [`Age::ALL`], and together they are exactly the bytes of the block. `now` is when the list was
    /// finished.
    pub fn ages(&self, layout: &Layout, now: u64) -> (Ages, Vec<[u64; 6]>) {
        let mut total = Ages::default();
        let entries = self.listing.entries.iter().enumerate();
        let files = entries.filter(|(_, entry)| !entry.is_directory);
        let blocks = layout.parts_of(files.map(|(at, file)| {
            let age = Age::of(file, now);
            total.add(age, file.on_disk);
            (at, age as usize, file.on_disk)
        }));
        (total, blocks)
    }

    /// The files on the whole drive that are marked as downloaded, and how much of them is in each block
    /// of `layout`, which must come from this view.
    pub fn downloaded(&self, layout: &Layout) -> (Downloaded, Vec<Sum>) {
        let found = downloaded(&self.listing);
        let files = found.files.iter().filter_map(|&at| {
            let file = self.listing.entries.get(at)?;
            Some((at, file.on_disk))
        });
        let blocks = layout.sums_of(files);
        (found, blocks)
    }

    /// The same as [`Self::sums_of`] for amounts that have no file here, such as what is gone from a folder: how much
    /// belongs to each block itself, without the blocks inside it. Each amount goes to the innermost
    /// block of its file or folder, so together they are all that belongs to anything on this map.
    pub fn own_sums_of(
        &self,
        layout: &Layout,
        amounts: impl Iterator<Item = (Item, u64)>,
    ) -> Vec<u64> {
        layout.own_sums_of(amounts)
    }

    /// What stands for an entry of the list on the map: for the top folder, that is the drive.
    pub fn item(&self, at: usize) -> Item {
        if is_top(self.listing.entries.get(at)) {
            Item::Drive
        } else {
            Item::At(at)
        }
    }

    /// The total of [`Self::arrived`] alone, which takes much less time.
    pub fn total(&self, period: Period) -> Sum {
        self.by_date.total(period)
    }

    /// What kind of file this is. `None` for a folder, and if there is no such file.
    pub fn category(&self, file: usize) -> Option<Category> {
        let entry = self.listing.entries.get(file)?;
        (!entry.is_directory).then(|| Category::of(entry))
    }

    /// What kind of files make up [`Self::total`]. See [`ByDate::by_category`].
    pub fn by_category(&self, period: Period) -> [(Category, Sum); 8] {
        self.by_date.by_category(period)
    }

    /// What arrived, and where. For a long period on a large drive, this is too slow to be asked at
    /// every step of a slider.
    pub fn arrived(&self, period: Period) -> Arrived {
        self.by_date.arrived(&self.listing, period)
    }

    pub fn may_have_grown(&self, period: Period) -> Grown {
        self.by_date.may_have_grown(&self.listing, period)
    }

    /// What a period lights up in one file, also if it has no block of its own. `None` if there is no
    /// such file.
    pub fn light_of(&self, file: usize, period: Period) -> Option<Light> {
        let entry = self.listing.entries.get(file)?;
        if entry.is_directory {
            return None;
        }
        let mut arrived = Sum::default();
        if period.contains(arrived_on(entry)) {
            arrived.add(entry.on_disk);
        }
        Some(Light {
            arrived,
            may_have_grown: self.may_have_grown(period).files.contains(&file),
        })
    }

    /// From the drive down to what this is in.
    fn folders(&self, item: Item) -> Vec<Item> {
        // The listing has no folder that is inside itself, so this ends.
        let mut folders: Vec<Item> = std::iter::successors(Some(item), |&item| match item {
            Item::Drive => None,
            Item::NtfsOwn | Item::Unknown => Some(Item::Drive),
            Item::At(at) => {
                let entry = self
                    .listing
                    .entries
                    .get(at)
                    .filter(|entry| !is_top(Some(entry)))?;
                Some(folder_of(&self.listing, entry))
            }
        })
        .skip(1)
        .collect();
        folders.reverse();
        folders
    }

    /// Whether all that takes space in this folder is one other folder, so that the map draws the two
    /// as one block.
    pub fn only_leads_on(&self, folder: Item) -> bool {
        let node = self.tree.node(folder);
        node.is_some_and(|node| layout::only_folder(&self.listing, &self.tree, node).is_some())
    }

    /// `None` if there is no such item.
    pub fn details(&self, item: Item) -> Option<Details> {
        let sum = self.tree.sum(self.tree.node(item)?);
        let Item::At(at) = item else {
            return Some(Details {
                paths: Vec::new(),
                folders: self.folders(item),
                is_folder: true,
                sum,
                dates: None,
            });
        };
        let entry = self.listing.entries.get(at)?;
        Some(Details {
            paths: self.listing.paths(entry).collect(),
            folders: self.folders(item),
            is_folder: entry.is_directory,
            sum,
            dates: Some(Dates {
                arrived: arrived_on(entry),
                modified: entry.modified,
            }),
        })
    }
}
