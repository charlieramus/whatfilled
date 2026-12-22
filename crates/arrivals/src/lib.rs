//! Turns a list of files and a period into WhatFilled's two answers:
//!
//! - [`arrived`]: files that appeared on the drive in the period.
//! - [`may_have_grown`]: large files that were there before and changed in the period.
//!
//! They are separate on purpose, and must never be added up. The size of a file that may have
//! grown is its full size, and nobody can tell how much of it is new.
//!
//! [`compare`] gives a third answer, kept apart from these two: what changed between two readings of
//! the same drive, measured to the byte.
//!
//! [`label`] says in a few words what some well-known files and folders are.
//! [`Category`] says what kind of file something is, by the ending of its name.
//! [`Age`] says for how long a file has been on the drive without a change.
//! [`downloaded`] finds the files that are marked as from the internet.
//!
//! All dates count 100 ns units since 1601, in UTC, as NTFS does.

#![forbid(unsafe_code)]
// What is on the drive is untrusted input, so library code must return errors, not panic.
// Tests are exempt: see clippy.toml.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable
)]

mod age;
mod by_date;
mod categories;
mod compare;
mod downloaded;
mod labels;
mod places;

use std::cmp::Reverse;

use whatfilled_ntfs::{Entry, Listing};

pub use age::{Age, Ages};
pub use by_date::{ByDate, Dated};
pub use categories::{Category, ending};
pub use compare::{Before, Change, Changes, Comparison, Gone, GoneFile, GoneFrom, NAMED, compare};
pub use downloaded::{Downloaded, downloaded, is_marked};
pub use labels::{label, label_of};
pub use places::{Place, Where};

/// Files smaller than this on disk are never said to have grown: 100 MB, as Windows counts.
pub const LARGE: u64 = 100 * 1024 * 1024;

/// From one moment to another. Both belong to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Period {
    pub from: u64,
    pub until: u64,
    /// When the list was finished. Later dates must be wrong, and are in no period.
    pub now: u64,
}

impl Period {
    /// The period that goes on until now.
    pub fn since(from: u64, now: u64) -> Period {
        let until = now;
        Period { from, until, now }
    }

    pub fn contains(&self, date: u64) -> bool {
        (self.from..=self.until.min(self.now)).contains(&date)
    }
}

/// Some files, and the space that they take on the disk.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sum {
    pub files: u64,
    pub bytes: u64,
}

impl Sum {
    /// Counts one more file. A sum that is too large for a number stays at the largest one.
    pub fn add(&mut self, bytes: u64) {
        self.files += 1;
        self.bytes = self.bytes.saturating_add(bytes);
    }
}

/// What appeared on the drive in a period. Each file counts once, whatever its number of names.
#[derive(Debug, Clone, Default)]
pub struct Arrived {
    /// All of it, including NTFS's own files and files in an unknown location.
    pub total: Sum,
    /// Positions in [`Listing::entries`], largest first.
    pub files: Vec<usize>,
    /// Where it is, largest first. Together they make up the total.
    pub places: Vec<Place>,
    /// Files that seem to have arrived in the future. They are not in the total.
    pub in_future: Sum,
    /// How many records of the drive could not be read. Their files are missing everywhere.
    pub unreadable: usize,
}

/// Large files that were there before a period and changed in it. There is no total, because that
/// would look like an amount of growth.
#[derive(Debug, Clone, Default)]
pub struct Grown {
    /// Positions in [`Listing::entries`], largest first.
    pub files: Vec<usize>,
    /// Large files that were there before and seem to have changed in the future. They are not
    /// in the list.
    pub in_future: usize,
}

/// When this file appeared on the drive: the latest of its own created date and the created
/// dates of its names.
///
/// Unzipping, or moving a file from another drive, can set the file's own date back, while its name
/// keeps the real one. A second name copies the file's own date at that time, so it is never later
/// than the real one. `LIMITS.md` lists when this is wrong.
pub fn arrived_on(file: &Entry) -> u64 {
    let names = file.names.iter().map(|name| name.created);
    names.fold(file.created, u64::max)
}

/// Finds what appeared in the period, and where it is.
///
/// This looks at every file. For many periods of one list, [`ByDate`] is faster.
pub fn arrived(listing: &Listing, period: Period) -> Arrived {
    let mut found = Vec::new();
    let mut in_future = Sum::default();
    for (at, file) in files(listing) {
        let date = arrived_on(file);
        if period.contains(date) {
            found.push(at);
        } else if date > period.now {
            in_future.add(file.on_disk);
        }
    }
    describe(listing, found, in_future)
}

/// The answer, when it is known which files arrived.
fn describe(listing: &Listing, mut files: Vec<usize>, in_future: Sum) -> Arrived {
    files.sort_unstable(); // Going through the list in its own order is much faster.
    let mut total = Sum::default();
    for file in files.iter().filter_map(|&at| listing.entries.get(at)) {
        total.add(file.on_disk);
    }
    let places = places::places(listing, &files, total.bytes);
    largest_first(listing, &mut files);
    Arrived {
        total,
        places,
        files,
        in_future,
        unreadable: listing.unreadable.len(),
    }
}

/// Finds the files of at least [`LARGE`] that appeared before the period and changed in it.
///
/// A file only has the date of its **last** change. For a period in the past, files that changed in
/// it and again later are missing here, and nothing on the drive shows which ones those are.
pub fn may_have_grown(listing: &Listing, period: Period) -> Grown {
    grown_among(listing, large(listing), period)
}

fn grown_among(listing: &Listing, large: impl Iterator<Item = usize>, period: Period) -> Grown {
    let mut result = Grown::default();
    for at in large {
        let Some(file) = listing.entries.get(at) else {
            continue;
        };
        if arrived_on(file) >= period.from {
            continue;
        }
        if period.contains(file.modified) {
            result.files.push(at);
        } else if file.modified > period.now {
            result.in_future += 1;
        }
    }
    largest_first(listing, &mut result.files);
    result
}

/// The files that are large enough to be said to have grown.
fn large(listing: &Listing) -> impl Iterator<Item = usize> {
    let large = files(listing).filter(|(_, file)| file.on_disk >= LARGE);
    large.map(|(at, _)| at)
}

fn files(listing: &Listing) -> impl Iterator<Item = (usize, &Entry)> {
    let entries = listing.entries.iter().enumerate();
    entries.filter(|(_, entry)| !entry.is_directory)
}

fn largest_first(listing: &Listing, files: &mut [usize]) {
    let size = |at: usize| listing.entries.get(at).map_or(0, |file| file.on_disk);
    let mut sizes: Vec<_> = files.iter().map(|&at| (Reverse(size(at)), at)).collect();
    sizes.sort_unstable();
    for (file, (_, at)) in files.iter_mut().zip(sizes) {
        *file = at;
    }
}
