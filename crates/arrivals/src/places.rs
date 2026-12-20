use std::cmp::Reverse;
use std::collections::HashMap;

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
    /// The file or folder that the location names, as a position in [`Listing::entries`].
    pub at: Option<usize>,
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
    /// The top folder. Everything in it has a place of its own.
    Top,
    At(usize),
    NtfsOwn,
    Unknown,
}

/// Splits what arrived into places that say something. "Users" would say little, so this starts with
/// everything directly on the drive, and goes down:
/// - into the one thing that holds more than half of what arrived in a folder, and
/// - into every folder that holds at least a tenth of all that arrived.
///
/// `files` should be in the order of the list. Everything that can be is worked out once per folder,
/// because there are millions of files, and looking up from each of them takes many seconds.
pub(crate) fn places(listing: &Listing, files: &[usize], total: u64) -> Vec<Place> {
    let all = listing.entries.len();

    // What arrived directly in each folder, and then in each folder with everything in it.
    let mut directly = vec![0_u64; all];
    let mut arrived_in = vec![false; all];
    let mut folders = Vec::new();
    for entry in files.iter().filter_map(|&at| listing.entries.get(at)) {
        let Some((folder, _)) = parent(listing, entry) else {
            continue;
        };
        if let Some(bytes) = directly.get_mut(folder) {
            *bytes = bytes.saturating_add(entry.on_disk);
        }
        mark(&mut arrived_in, folder, &mut folders);
    }
    let mut bytes_in = vec![0_u64; all];
    let with_files = folders.len();
    for number in 0..with_files {
        let Some(&folder) = folders.get(number) else {
            break;
        };
        let more = directly.get(folder).copied().unwrap_or(0);
        for at in up_from(listing, folder) {
            if let Some(bytes) = bytes_in.get_mut(at) {
                *bytes = bytes.saturating_add(more);
            }
            mark(&mut arrived_in, at, &mut folders);
        }
    }
    drop((directly, arrived_in));

    // Everything that becomes a place if the folder it is in is one too, and those folders.
    let mut worth_it = vec![false; all];
    let mut split = vec![false; all];
    for &at in files.iter().chain(&folders) {
        let Some(entry) = listing.entries.get(at) else {
            continue;
        };
        let Some((parent, folder)) = parent(listing, entry) else {
            continue;
        };
        if folder.reference.record == ROOT {
            set(&mut worth_it, at);
            continue;
        }
        let bytes = if entry.is_directory {
            bytes_in.get(at).copied().unwrap_or(0)
        } else {
            entry.on_disk
        };
        let in_parent = bytes_in.get(parent).copied().unwrap_or(0);
        let most = bytes > in_parent / 2;
        let large = entry.is_directory && bytes >= total.div_ceil(10);
        if bytes > 0 && (most || large) {
            set(&mut worth_it, at);
            set(&mut split, parent);
        }
    }

    let mut found: HashMap<Spot, Vec<(u64, u64)>> = HashMap::new();
    let mut spots = vec![None; all];
    let mut way = Vec::new();
    for &file in files {
        let Some(entry) = listing.entries.get(file) else {
            continue;
        };
        let spot = match spot(listing, file, &worth_it, &mut spots, &mut way) {
            Spot::Top => Spot::Unknown, // A file can't be the top folder.
            spot => spot,
        };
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
            let at = match spot {
                Spot::At(at) => Some(at),
                _ => None,
            };
            let location = match spot {
                Spot::At(at) if split.get(at) == Some(&true) => {
                    Where::ElsewhereIn(path(at).unwrap_or_default())
                }
                Spot::At(at) => Where::In(path(at).unwrap_or_default()),
                Spot::NtfsOwn => Where::NtfsOwn,
                Spot::Unknown | Spot::Top => Where::Unknown,
            };
            place(location, at, dates)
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
fn place(location: Where, at: Option<usize>, mut dates: Vec<(u64, u64)>) -> Place {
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
        at,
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

/// Goes up from this file to the first folder whose spot is known, and then finds the spot of each
/// one on the way back down. `way` is only there so that its memory is used again.
fn spot(
    listing: &Listing,
    file: usize,
    worth_it: &[bool],
    spots: &mut [Option<Spot>],
    way: &mut Vec<usize>,
) -> Spot {
    let (mut above, mut parent) = (None, None);
    way.clear();
    for at in up_from(listing, file) {
        above = spots.get(at).copied().flatten();
        if above.is_some() {
            parent = Some(at);
            break;
        }
        way.push(at);
    }
    for &at in way.iter().rev() {
        let record = listing.entries.get(at).map(|entry| entry.reference.record);
        let is_worth_it = worth_it.get(at) == Some(&true);
        let here = match above {
            _ if record.is_some_and(is_ntfs_own) => Spot::NtfsOwn,
            None if record == Some(ROOT) => Spot::Top,
            None => Spot::Unknown,
            Some(Spot::Top) if is_worth_it => Spot::At(at),
            Some(Spot::At(folder)) if is_worth_it && parent == Some(folder) => Spot::At(at),
            Some(spot) => spot,
        };
        if let Some(known) = spots.get_mut(at) {
            *known = Some(here);
        }
        (above, parent) = (Some(here), Some(at));
    }
    above.unwrap_or(Spot::Unknown)
}

fn set(marks: &mut [bool], at: usize) {
    if let Some(mark) = marks.get_mut(at) {
        *mark = true;
    }
}

/// Adds `at` to the list if it is not marked yet.
fn mark(marks: &mut [bool], at: usize, list: &mut Vec<usize>) {
    if marks.get(at) == Some(&false) {
        set(marks, at);
        list.push(at);
    }
}

fn is_ntfs_own(record: u64) -> bool {
    record < FIRST_NORMAL_RECORD && record != ROOT
}
