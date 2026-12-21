//! What changed on one drive between two readings in the same open window.
//!
//! The first reading is kept small, as a [`Before`]: no dates, only what is needed to find each file
//! again and to measure it, and the names of the files that take at least [`NAMED`]. Files are found
//! again by their record and its sequence number, never by their path, so a file that was renamed or
//! moved did not change.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::sync::Arc;

use whatfilled_ntfs::{FileReference, Listing, UNKNOWN_LOCATION};

use crate::Sum;

/// A file that takes at least this much on the disk is still known by name when it is gone: 1 MB, as
/// Windows counts.
pub const NAMED: u64 = 1024 * 1024;

/// The record of the drive's top folder.
const ROOT: u64 = 5;
/// Record numbers have 48 bits on disk, and the sequence number the other 16 of a reference.
const RECORD_BITS: u32 = 48;
/// The folder of something in an unknown location, or of the top folder. No real reference has
/// it: it would be the last record of a Master File Table of 288 PB.
const NO_FOLDER: u64 = u64::MAX;
/// Stands in place of the bytes of a folder, which are always 0.
const FOLDER: u64 = u64::MAX;

/// A reading, kept small. For each file and folder, 24 bytes: its reference, the reference of the
/// folder its first name is in, and its bytes on the disk. About 46 MB for the 1.9 million records
/// of a large C: drive, where the whole list takes about 450 MB. The names of large files, and of the
/// folders that lead to them, come on top.
#[derive(Debug, Clone, Default)]
pub struct Before {
    /// In order of reference.
    kept: Box<[Kept]>,
    /// Records that could not be read. What is in them now is neither new nor gone.
    unreadable: Box<[u64]>,
    /// Shared with the [`Gone`] of a comparison, so that a path is only put together when it is
    /// asked for. On a damaged drive, all of them together could be many GB.
    names: Arc<Names>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Kept {
    /// The record number, with the sequence number in the top 16 bits, as on the disk.
    reference: u64,
    folder: u64,
    /// [`FOLDER`] for a folder. A file can't take all of a number's bytes, so this tells them apart.
    on_disk: u64,
}

impl Kept {
    fn is_folder(&self) -> bool {
        self.on_disk == FOLDER
    }
}

/// The names of the large files, and once each those of the folders above them. Every name comes
/// after that of its folder, so a path always ends, whatever was on the disk.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Names {
    /// All names, one after another.
    text: Box<str>,
    names: Box<[Name]>,
    /// The reference of each large file and the position of its name, in order of reference.
    files: Box<[(u64, u32)]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Name {
    /// The position of the folder's name, or [`TOP`] or [`UNKNOWN`].
    folder: u32,
    /// Where the name ends in [`Names::text`]. It starts where the one before it ends.
    end: u32,
}

/// In the place of a folder's name: directly in the top folder.
const TOP: u32 = u32::MAX;
/// In the place of a folder's name: in an unknown location.
const UNKNOWN: u32 = u32::MAX - 1;

impl Names {
    fn new(listing: &Listing) -> Names {
        let mut text = String::new();
        let mut names = Vec::new();
        let mut files = Vec::new();
        // `None` if there are more names than fit. A file without one is still counted by folder.
        let mut add = |folder: u32, name: &str| {
            let at = u32::try_from(names.len()).ok().filter(|&at| at < UNKNOWN)?;
            let end = u32::try_from(text.len().checked_add(name.len())?).ok()?;
            text.push_str(name);
            names.push(Name { folder, end });
            Some(at)
        };
        // For each folder that was looked at, by its position in the listing.
        let mut folders: HashMap<usize, u32> = HashMap::new();
        let mut way = Vec::new();
        'files: for entry in &listing.entries {
            if entry.is_directory || entry.on_disk < NAMED {
                continue;
            }
            let (Some(reference), Some(name)) = (pack(entry.reference), entry.names.first()) else {
                continue;
            };
            // Up to the first folder that is known already, and then down again.
            way.clear();
            let mut next = name.parent;
            let mut folder = loop {
                let Some((at, above)) = next.and_then(|at| Some((at, listing.entries.get(at)?)))
                else {
                    break UNKNOWN;
                };
                if above.reference.record == ROOT {
                    break TOP;
                }
                if let Some(&known) = folders.get(&at) {
                    break known;
                }
                let Some(name) = above.names.first() else {
                    break UNKNOWN;
                };
                // Until its name is added. A folder that is inside itself is met again on the way,
                // and is in an unknown location then.
                folders.insert(at, UNKNOWN);
                way.push((at, &*name.text));
                next = name.parent;
            };
            for &(at, name) in way.iter().rev() {
                let Some(added) = add(folder, name) else {
                    break 'files;
                };
                folders.insert(at, added);
                folder = added;
            }
            let Some(at) = add(folder, &name.text) else {
                break;
            };
            files.push((reference, at));
        }
        files.sort_unstable();
        Names {
            text: text.into(),
            names: names.into(),
            files: files.into(),
        }
    }

    fn memory(&self) -> usize {
        self.text.len() + size_of_val(&*self.names) + size_of_val(&*self.files)
    }

    fn find(&self, reference: u64) -> Option<u32> {
        let at = self.files.binary_search_by_key(&reference, |file| file.0);
        at.ok().and_then(|at| self.files.get(at)).map(|file| file.1)
    }

    /// As [`Listing::paths`] writes it.
    fn path(&self, at: u32) -> String {
        let mut parts = Vec::new();
        let mut next = at;
        while next != TOP {
            // Also for `UNKNOWN`, which is no position.
            let index = next as usize;
            let Some(name) = self.names.get(index) else {
                parts.push(UNKNOWN_LOCATION);
                break;
            };
            let before = index.checked_sub(1).and_then(|at| self.names.get(at));
            let start = before.map_or(0, |name| name.end as usize);
            let text = self.text.get(start..name.end as usize);
            parts.push(text.unwrap_or_default());
            next = name.folder;
        }
        parts.reverse();
        parts.join("\\")
    }
}

/// As on the disk. `None` for a record number that can't be on the disk.
fn pack(reference: FileReference) -> Option<u64> {
    (reference.record >> RECORD_BITS == 0)
        .then(|| reference.record | u64::from(reference.sequence) << RECORD_BITS)
}

impl Before {
    /// Keeps what a comparison needs of this reading. The reading can be dropped after this.
    pub fn new(listing: &Listing) -> Before {
        let mut kept = Vec::new();
        // Exactly as much as is needed: this is kept while a whole second list is read.
        let _ = kept.try_reserve_exact(listing.entries.len());
        for entry in &listing.entries {
            let Some(reference) = pack(entry.reference) else {
                continue;
            };
            let folder = entry.names.first().and_then(|name| name.parent);
            let folder = folder.and_then(|at| listing.entries.get(at));
            let folder = folder.and_then(|folder| pack(folder.reference));
            let on_disk = if entry.is_directory {
                FOLDER
            } else {
                entry.on_disk.min(FOLDER - 1)
            };
            kept.push(Kept {
                reference,
                folder: folder.unwrap_or(NO_FOLDER),
                on_disk,
            });
        }
        // The list is in order of record already, unless it is damaged.
        kept.sort_unstable_by_key(|kept| kept.reference);
        let mut unreadable: Vec<u64> = listing.unreadable.iter().map(|(at, _)| *at).collect();
        unreadable.sort_unstable();
        Before {
            kept: kept.into_boxed_slice(),
            unreadable: unreadable.into_boxed_slice(),
            names: Arc::new(Names::new(listing)),
        }
    }

    /// The memory that this takes, in bytes, without the few bytes of the struct itself.
    pub fn memory(&self) -> usize {
        size_of_val(&*self.kept) + size_of_val(&*self.unreadable) + self.names.memory()
    }

    /// The part of [`Before::memory`] that the names take.
    pub fn memory_of_names(&self) -> usize {
        self.names.memory()
    }

    /// How many files were kept with their name: those of at least [`NAMED`].
    pub fn named(&self) -> usize {
        self.names.files.len()
    }

    /// How many files and folders were kept.
    pub fn len(&self) -> usize {
        self.kept.len()
    }

    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }

    /// Its position in [`Before::kept`].
    fn find(&self, reference: u64) -> Option<usize> {
        let at = self
            .kept
            .binary_search_by_key(&reference, |kept| kept.reference);
        at.ok()
    }

    fn was_unreadable(&self, record: u64) -> bool {
        self.unreadable.binary_search(&record).is_ok()
    }
}

/// What changed between a [`Before`] and a new reading. Each of the four is about files only, and
/// counts bytes on the disk. They are never added up: what is gone did not make room for what is new.
#[derive(Debug, Clone, Default)]
pub struct Comparison {
    /// Files that were not there before. A record that NTFS used again for another file is new.
    pub new: Changes,
    /// Files that take more space on the disk than before, by how much more.
    pub grew: Changes,
    /// Files that take less space on the disk than before, by how much less.
    pub shrank: Changes,
    /// Files that are not there any more, by the folder they were in, and the large ones by name.
    pub gone: Gone,
    /// Records that could not be read in one of the two readings, or that make no sense. Their
    /// files are in none of the four.
    pub unknown: usize,
}

/// Some files that changed, and by how much in all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes {
    /// `bytes` is how much is new, or how much more or less there is than before.
    pub total: Sum,
    /// Every one of them, largest change first. Lists show the first of these.
    pub files: Vec<Change>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Change {
    /// The file, as a position in the new reading's [`Listing::entries`].
    pub at: usize,
    pub bytes: u64,
}

/// What is not there any more. Nobody can tell why: a program that saves a file by replacing it makes
/// the old one gone too.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Gone {
    pub total: Sum,
    /// Largest first. Together they make up the total.
    pub folders: Vec<GoneFrom>,
    /// Those that took at least [`NAMED`], largest first: another view of the same total, and nothing
    /// to add to the folders.
    pub files: Vec<GoneFile>,
    names: Arc<Names>,
}

impl Gone {
    /// The path that this file had at the first reading, without a drive letter: that of its first
    /// name, as [`Listing::paths`] writes it.
    pub fn path(&self, file: &GoneFile) -> String {
        self.names.path(file.name)
    }
}

/// A file that is not there any more. [`Gone::path`] has its old path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GoneFile {
    /// What it took on the disk.
    pub bytes: u64,
    /// The folder it was in, as in [`GoneFrom::at`].
    pub at: Option<usize>,
    /// Its position in [`Names::names`].
    name: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoneFrom {
    /// The folder the files were in, as a position in the new reading's [`Listing::entries`]. If
    /// that folder is gone too, the nearest one above it that is still there. `None` if even the
    /// top folder can't be found.
    pub at: Option<usize>,
    pub sum: Sum,
}

/// Finds what is new, gone, grew and shrank since the first reading. A file whose size on the
/// disk is the same is not in it, even if its date or its contents changed.
///
/// Both readings come from the disk, so anything can be in them: a damaged or unrelated pair gives
/// a strange answer, never a crash.
pub fn compare(before: &Before, listing: &Listing) -> Comparison {
    let mut result = Comparison::default();
    let mut seen = vec![false; before.kept.len()];
    // Where each folder of the first reading is in the new one.
    let mut folders_now: HashMap<usize, usize> = HashMap::new();
    let unreadable_now = {
        let mut records: Vec<u64> = listing.unreadable.iter().map(|(at, _)| *at).collect();
        records.sort_unstable();
        records
    };

    for (at, entry) in listing.entries.iter().enumerate() {
        let Some(reference) = pack(entry.reference) else {
            result.unknown += usize::from(!entry.is_directory);
            continue;
        };
        let found = before.find(reference);
        let kept = found.and_then(|index| before.kept.get(index).map(|kept| (index, kept)));
        match kept {
            // A file that was a folder, or the other way around, makes no sense. It is new, and
            // what was there is gone.
            Some((index, kept)) if kept.is_folder() == entry.is_directory => {
                if let Some(seen) = seen.get_mut(index) {
                    *seen = true;
                }
                if entry.is_directory {
                    folders_now.insert(index, at);
                } else if entry.on_disk > kept.on_disk {
                    add(&mut result.grew, at, entry.on_disk - kept.on_disk);
                } else if entry.on_disk < kept.on_disk {
                    add(&mut result.shrank, at, kept.on_disk - entry.on_disk);
                }
            }
            _ if entry.is_directory => {}
            _ if before.was_unreadable(entry.reference.record) => result.unknown += 1,
            _ => add(&mut result.new, at, entry.on_disk),
        }
    }

    let top = listing
        .entries
        .iter()
        .position(|entry| entry.is_directory && entry.reference.record == ROOT);
    let mut places = Places {
        before,
        folders_now: &folders_now,
        top,
        known: HashMap::new(),
    };
    let mut gone: HashMap<Option<usize>, Sum> = HashMap::new();
    for (kept, _) in before.kept.iter().zip(&seen).filter(|(_, seen)| !**seen) {
        if kept.is_folder() {
            continue;
        }
        let record = kept.reference & ((1 << RECORD_BITS) - 1);
        if unreadable_now.binary_search(&record).is_ok() {
            result.unknown += 1;
            continue;
        }
        result.gone.total.add(kept.on_disk);
        let at = places.folder_now(kept.folder);
        gone.entry(at).or_default().add(kept.on_disk);
        if kept.on_disk >= NAMED
            && let Some(name) = before.names.find(kept.reference)
        {
            result.gone.files.push(GoneFile {
                bytes: kept.on_disk,
                at,
                name,
            });
        }
    }
    result.gone.names = Arc::clone(&before.names);
    result
        .gone
        .files
        .sort_unstable_by_key(|file| (Reverse(file.bytes), file.name));
    let mut folders: Vec<GoneFrom> = gone
        .into_iter()
        .map(|(at, sum)| GoneFrom { at, sum })
        .collect();
    folders.sort_unstable_by_key(|place| {
        (Reverse(place.sum.bytes), Reverse(place.sum.files), place.at)
    });
    result.gone.folders = folders;

    for changes in [&mut result.new, &mut result.grew, &mut result.shrank] {
        changes
            .files
            .sort_unstable_by_key(|change| (Reverse(change.bytes), change.at));
    }
    result
}

fn add(changes: &mut Changes, at: usize, bytes: u64) {
    changes.total.add(bytes);
    changes.files.push(Change { at, bytes });
}

/// Finds where in the new reading the files of a folder of the first reading are.
struct Places<'a> {
    before: &'a Before,
    folders_now: &'a HashMap<usize, usize>,
    top: Option<usize>,
    /// For each folder of the first reading that was looked at already, the answer.
    known: HashMap<usize, Option<usize>>,
}

impl Places<'_> {
    /// The folder with this reference if it is still there, or the nearest one above it that is.
    /// Else the top folder.
    fn folder_now(&mut self, folder: u64) -> Option<usize> {
        let mut way = Vec::new();
        let mut next = folder;
        let mut found = None;
        // Folders can contain each other in a damaged reading. A way longer than all folders
        // must be such a loop.
        while way.len() <= self.before.kept.len() {
            let Some(index) = self.before.find(next) else {
                break;
            };
            if let Some(&known) = self.known.get(&index) {
                found = known;
                break;
            }
            way.push(index);
            if let Some(&at) = self.folders_now.get(&index) {
                found = Some(at);
                break;
            }
            match self.before.kept.get(index) {
                Some(kept) if kept.folder != NO_FOLDER && kept.is_folder() => next = kept.folder,
                _ => break,
            }
        }
        let found = found.or(self.top);
        for index in way {
            self.known.insert(index, found);
        }
        found
    }
}
