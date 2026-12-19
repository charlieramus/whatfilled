//! Turns a list of files and a period into WhatFilled's two answers:
//!
//! - [`arrived`]: files that appeared on the drive in the period.
//! - [`may_have_grown`]: large files that were there before and changed in the period.
//!
//! They are separate on purpose, and must never be added up. The size of a file that may have
//! grown is its full size, and nobody can tell how much of it is new.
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

mod places;

use whatfilled_ntfs::{Entry, Listing};

pub use places::{Place, Where};

/// Files smaller than this on disk are never said to have grown: 100 MB, as Windows counts.
pub const LARGE: u64 = 100 * 1024 * 1024;

/// From one moment to another. Both belong to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Period {
    pub from: u64,
    /// When the list was finished. Later dates must be wrong.
    pub now: u64,
}

impl Period {
    fn contains(&self, date: u64) -> bool {
        (self.from..=self.now).contains(&date)
    }
}

/// Some files, and the space that they take on the disk.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sum {
    pub files: u64,
    pub bytes: u64,
}

impl Sum {
    fn add(&mut self, bytes: u64) {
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
pub fn arrived(listing: &Listing, period: Period) -> Arrived {
    let mut result = Arrived {
        unreadable: listing.unreadable.len(),
        ..Arrived::default()
    };
    for (at, file) in files(listing) {
        let date = arrived_on(file);
        if period.contains(date) {
            result.total.add(file.on_disk);
            result.files.push(at);
        } else if date > period.now {
            result.in_future.add(file.on_disk);
        }
    }
    largest_first(listing, &mut result.files);
    result.places = places::places(listing, &result.files, result.total.bytes);
    result
}

/// Finds the files of at least [`LARGE`] that appeared before the period and changed in it.
pub fn may_have_grown(listing: &Listing, period: Period) -> Grown {
    let mut result = Grown::default();
    let large = files(listing).filter(|(_, file)| file.on_disk >= LARGE);
    for (at, file) in large.filter(|(_, file)| arrived_on(file) < period.from) {
        if period.contains(file.modified) {
            result.files.push(at);
        } else if file.modified > period.now {
            result.in_future += 1;
        }
    }
    largest_first(listing, &mut result.files);
    result
}

fn files(listing: &Listing) -> impl Iterator<Item = (usize, &Entry)> {
    let entries = listing.entries.iter().enumerate();
    entries.filter(|(_, entry)| !entry.is_directory)
}

fn largest_first(listing: &Listing, files: &mut [usize]) {
    let size = |at: &usize| listing.entries.get(*at).map_or(0, |file| file.on_disk);
    files.sort_by_key(|at| std::cmp::Reverse(size(at))); // Equal sizes stay in order.
}
