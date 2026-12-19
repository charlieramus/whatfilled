use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use whatfilled_ntfs::{Entry, Listing};

use crate::{Sum, arrived_on};

/// The record of the drive's top folder.
const ROOT: u64 = 5;
/// The first records are NTFS's own. One of them is a folder, `$Extend`, with more of its files.
const FIRST_NORMAL_RECORD: u64 = 24;

/// Where a part of what arrived is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub location: Where,
    pub sum: Sum,
    /// Most of it arrived between these two dates: the first and the last tenth are left out, so
    /// that a few small files don't make the time look longer.
    pub mostly: (u64, u64),
}

/// Paths have no drive letter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Where {
    /// A file, or a folder with everything in it.
    In(String),
    /// A folder, without the things in it that are places themselves.
    ElsewhereIn(String),
    /// Files that NTFS keeps for itself, such as `$MFT`. Windows hides them.
    NtfsOwn,
    /// Files whose folder could not be found.
    Unknown,
}

/// Where a file or folder belongs when it is not in any other place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Spot {
    At(usize),
    NtfsOwn,
    Unknown,
}

/// Splits what arrived into places that say something. "Users" would say little, so this starts with
/// everything directly on the drive, and goes down:
/// - into the one thing that holds more than half of what arrived in a folder, and
/// - into every folder that holds at least a tenth of all that arrived.
pub(crate) fn places(listing: &Listing, files: &[usize], total: u64) -> Vec<Place> {
    let on_disk = |at: usize| listing.entries.get(at).map_or(0, |file| file.on_disk);

    // What arrived in each folder, with everything in it.
    let mut bytes_in: HashMap<usize, u64> = HashMap::new();
    for &file in files {
        for at in up_from(listing, file) {
            let bytes = bytes_in.entry(at).or_default();
            *bytes = bytes.saturating_add(on_disk(file));
        }
    }

    // Everything that becomes a place if the folder it is in is one too, and those folders.
    let mut worth_it = HashSet::new();
    let mut split = HashSet::new();
    for (&at, &bytes) in &bytes_in {
        let Some(entry) = listing.entries.get(at) else {
            continue;
        };
        let Some((parent, folder)) = parent(listing, entry) else {
            continue;
        };
        if folder.reference.record == ROOT {
            worth_it.insert(at);
            continue;
        }
        let in_parent = bytes_in.get(&parent).copied().unwrap_or(0);
        let most = bytes > in_parent / 2;
        let large = entry.is_directory && bytes >= total.div_ceil(10);
        if bytes > 0 && (most || large) {
            worth_it.insert(at);
            split.insert(parent);
        }
    }

    let mut found: HashMap<Spot, Vec<(u64, u64)>> = HashMap::new();
    for &file in files {
        let Some(entry) = listing.entries.get(file) else {
            continue;
        };
        let spot = spot(listing, file, &worth_it);
        let dates = found.entry(spot).or_default();
        dates.push((arrived_on(entry), entry.on_disk));
    }
    let mut places: Vec<Place> = found
        .into_iter()
        .map(|(spot, dates)| {
            let path = |at| {
                let entry = listing.entries.get(at);
                entry.and_then(|entry| listing.paths(entry).next())
            };
            let location = match spot {
                Spot::At(at) if split.contains(&at) => {
                    Where::ElsewhereIn(path(at).unwrap_or_default())
                }
                Spot::At(at) => Where::In(path(at).unwrap_or_default()),
                Spot::NtfsOwn => Where::NtfsOwn,
                Spot::Unknown => Where::Unknown,
            };
            place(location, dates)
        })
        .collect();
    places.sort_by(|a, b| {
        let key = |place: &Place| (Reverse(place.sum.bytes), Reverse(place.sum.files));
        let by_path = || format!("{:?}", a.location).cmp(&format!("{:?}", b.location));
        key(a).cmp(&key(b)).then_with(by_path)
    });
    places
}

/// `dates` holds the date and the size of each file.
fn place(location: Where, mut dates: Vec<(u64, u64)>) -> Place {
    dates.sort_unstable();
    let mut sum = Sum::default();
    dates.iter().for_each(|&(_, bytes)| sum.add(bytes));
    // The date of the file in which this part of all bytes is reached.
    let reached = |part: u64| {
        let mut bytes = 0_u64;
        let mut date = 0;
        for &(next, size) in &dates {
            date = next;
            bytes = bytes.saturating_add(size);
            if bytes >= part {
                break;
            }
        }
        date
    };
    let tenth = sum.bytes / 10;
    Place {
        location,
        sum,
        mostly: (reached(tenth), reached(sum.bytes - tenth)),
    }
}

/// The folder that the first name of this is in. `None` for the top folder, and in an unknown
/// location.
fn parent<'a>(listing: &'a Listing, entry: &Entry) -> Option<(usize, &'a Entry)> {
    let at = entry.names.first()?.parent?;
    Some((at, listing.entries.get(at)?))
}

/// This file, the folder it is in, the folder that one is in, and so on. Ends, because the parser
/// and the helper's reader both make sure of it.
fn up_from(listing: &Listing, file: usize) -> impl Iterator<Item = usize> {
    std::iter::successors(Some(file), |&at| {
        let entry = listing.entries.get(at)?;
        parent(listing, entry).map(|(at, _)| at)
    })
}

/// Goes down from the top folder towards this file, as long as it is worth it.
fn spot(listing: &Listing, file: usize, worth_it: &HashSet<usize>) -> Spot {
    let record = |at: &usize| listing.entries.get(*at).map(|entry| entry.reference.record);
    let mut way: Vec<usize> = up_from(listing, file).collect();
    if way.iter().filter_map(record).any(is_ntfs_own) {
        return Spot::NtfsOwn;
    }
    if way.pop().as_ref().and_then(record) != Some(ROOT) {
        return Spot::Unknown;
    }
    let down = way.into_iter().rev();
    let last = down.take_while(|at| worth_it.contains(at)).last();
    last.map_or(Spot::Unknown, Spot::At)
}

fn is_ntfs_own(record: u64) -> bool {
    record < FIRST_NORMAL_RECORD && record != ROOT
}
