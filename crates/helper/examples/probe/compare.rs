//! Compares the listing of a live drive with what Windows itself says, and prints counts.
//!
//! It walks the folders that can be opened, next to the same folders in the listing, so equal
//! names at every step also mean equal paths. The drive is in use meanwhile. What differs is
//! looked up again in a second listing, made after Windows has written everything that it still
//! had in memory. That tells a late write and a change from an error.

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, Metadata};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Duration;
use whatfilled_ntfs::{Content, Entry, FileReference, Listing, ReadAt, Volume};

const THREADS: usize = 6;
const ROOT: u64 = 5;
/// `$Extend`, which holds more of NTFS's own files.
const EXTEND: u64 = 11;
const FIRST_NORMAL_RECORD: u64 = 24;
const DIRECTORY: u32 = 0x10;
/// The kind of attribute that holds a folder's list of what is in it.
const INDEX_ALLOCATION: u32 = 0xA0;

/// The names in each folder: the folder's position, the entry's position and which name it is.
struct Inside<'a> {
    listing: &'a Listing,
    sorted: Vec<(u32, u32, u16)>,
}

impl<'a> Inside<'a> {
    fn new(listing: &'a Listing) -> Self {
        let mut sorted = Vec::new();
        for (at, entry) in listing.entries.iter().enumerate() {
            for (which, name) in entry.names.iter().enumerate() {
                if let Some(parent) = name.parent {
                    sorted.push((parent as u32, at as u32, which as u16));
                }
            }
        }
        sorted.sort_unstable();
        Inside { listing, sorted }
    }

    /// The position of each entry in this folder, with its name.
    fn of(&self, folder: usize) -> impl Iterator<Item = (usize, &'a str)> {
        let first = self.sorted.partition_point(|x| (x.0 as usize) < folder);
        self.sorted[first..]
            .iter()
            .take_while(move |x| x.0 as usize == folder)
            .map(|x| {
                let name = &self.listing.entries[x.1 as usize].names[x.2 as usize];
                (x.1 as usize, &*name.text)
            })
    }

    /// How many names are in this folder and all folders in it, and how many bytes.
    fn everything_in(&self, folder: usize) -> (usize, u64) {
        let (mut names, mut bytes) = (0, 0);
        let mut folders = vec![folder];
        while let Some(folder) = folders.pop() {
            for (at, _) in self.of(folder) {
                let entry = &self.listing.entries[at];
                names += 1;
                bytes += entry.on_disk;
                if entry.is_directory {
                    folders.push(at);
                }
            }
        }
        (names, bytes)
    }
}

/// What both sides know about a file or folder.
#[derive(Clone, Copy, PartialEq)]
struct Facts {
    is_directory: bool,
    /// 0 for a folder.
    size: u64,
    created: u64,
    modified: u64,
}

impl Facts {
    fn listed(entry: &Entry) -> Facts {
        Facts {
            is_directory: entry.is_directory,
            size: if entry.is_directory { 0 } else { entry.size },
            created: entry.created,
            modified: entry.modified,
        }
    }

    fn windows(data: &Metadata) -> Facts {
        let is_directory = data.file_attributes() & DIRECTORY != 0;
        Facts {
            is_directory,
            size: if is_directory { 0 } else { data.file_size() },
            created: data.creation_time(),
            modified: data.last_write_time(),
        }
    }

    fn differences(&self, other: &Facts) -> Vec<&'static str> {
        let fields = [
            ("kind", self.is_directory != other.is_directory),
            ("size", self.size != other.size),
            ("created", self.created != other.created),
            ("modified", self.modified != other.modified),
        ];
        let different = fields.into_iter().filter(|field| field.1);
        different.map(|field| field.0).collect()
    }
}

enum Difference {
    /// Position in the listing, and what Windows says when it opens the file itself.
    Fields(usize, Facts, u32),
    OnlyListed(usize, PathBuf),
    /// The folder's position in the listing.
    OnlyWindows(usize, String, PathBuf, u32),
}

#[derive(Default)]
struct Found {
    /// Equal to what the folder says about its files.
    same: usize,
    /// Equal only to what Windows says when it opens the file. Folders keep a copy of sizes and
    /// dates, which Windows updates late, and not at all for other hard links.
    same_when_opened: usize,
    differences: Vec<Difference>,
    refused: Vec<usize>,
    ntfs_own: Vec<usize>,
    next: Vec<(PathBuf, usize)>,
}

/// Compares what is directly in one folder.
fn check_folder(inside: &Inside, path: &PathBuf, folder: usize, found: &mut Found) {
    let entries = &inside.listing.entries;
    let Ok(files) = fs::read_dir(path) else {
        found.refused.push(folder);
        return;
    };
    let mut listed: HashMap<&str, usize> = inside.of(folder).map(|(at, n)| (n, at)).collect();
    for file in files {
        let Ok(file) = file else {
            found.refused.push(folder);
            return;
        };
        let Ok(data) = file.metadata() else { continue };
        let name = file.file_name().to_string_lossy().into_owned();
        let Some(at) = listed.remove(name.as_str()) else {
            let flags = data.file_attributes();
            let only = Difference::OnlyWindows(folder, name, file.path(), flags);
            found.differences.push(only);
            continue;
        };
        let ours = Facts::listed(&entries[at]);
        if ours == Facts::windows(&data) {
            found.same += 1;
        } else if let Ok(opened) = fs::symlink_metadata(file.path()) {
            let theirs = Facts::windows(&opened);
            if ours == theirs {
                found.same_when_opened += 1;
            } else {
                let flags = opened.file_attributes();
                found
                    .differences
                    .push(Difference::Fields(at, theirs, flags));
            }
        } else {
            // Windows will not open some files that are in use, such as the page file.
            let theirs = Facts::windows(&data);
            let flags = data.file_attributes();
            found
                .differences
                .push(Difference::Fields(at, theirs, flags));
        }
        // Links to other folders are not followed. What they point to is also found directly.
        let is_link = file.file_type().is_ok_and(|kind| kind.is_symlink());
        if data.file_attributes() & DIRECTORY != 0 && !is_link {
            found.next.push((file.path(), at));
        }
    }
    for (name, at) in listed {
        if entries[folder].reference.record == ROOT
            && entries[at].reference.record < FIRST_NORMAL_RECORD
        {
            found.ntfs_own.push(at);
        } else {
            let only = Difference::OnlyListed(at, path.join(name));
            found.differences.push(only);
        }
    }
}

/// Walks these folders and everything in them, one level at a time. Without any, the whole drive.
/// `record:123` stands for just the folder that this record is in, without the folders in it.
fn walk(inside: &Inside, drive: &str, only: &[String]) -> Found {
    let entries = &inside.listing.entries;
    let root = entries.iter().position(|e| e.reference.record == ROOT);
    let mut all = Found::default();
    let top = (PathBuf::from(format!(r"\\?\{drive}:\")), root.unwrap_or(0));
    let mut level = vec![top.clone()];
    if !only.is_empty() {
        let find = |folder: &String| {
            folder
                .split('\\')
                .try_fold(top.clone(), |(path, at), part| {
                    let (at, name) = inside
                        .of(at)
                        .find(|(_, name)| name.eq_ignore_ascii_case(part))?;
                    Some((path.join(name), at))
                })
        };
        let holding = |record: &str| {
            let record = record.parse::<u64>().ok()?;
            let entry = entries.iter().find(|e| e.reference.record == record)?;
            let folder = entry.names.first()?.parent?;
            let path = inside.listing.paths(&entries[folder]).next()?;
            Some((top.0.join(path), folder))
        };
        level = only
            .iter()
            .filter_map(|text| match text.strip_prefix("record:") {
                Some(record) => holding(record),
                None => find(text),
            })
            .collect();
        level.sort();
        level.dedup();
        println!("folders to compare          {}", level.len());
    }
    while !level.is_empty() {
        let next_folder = AtomicUsize::new(0);
        let parts = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..THREADS {
                scope.spawn(|| {
                    let mut found = Found::default();
                    while let Some((path, at)) = level.get(next_folder.fetch_add(1, Relaxed)) {
                        check_folder(inside, path, *at, &mut found);
                    }
                    parts.lock().unwrap().push(found);
                });
            }
        });
        level = Vec::new();
        for part in parts.into_inner().unwrap() {
            all.same += part.same;
            all.same_when_opened += part.same_when_opened;
            all.differences.extend(part.differences);
            all.refused.extend(part.refused);
            all.ntfs_own.extend(part.ntfs_own);
            level.extend(part.next);
        }
        if only.iter().any(|text| text.starts_with("record:")) {
            break;
        }
    }
    all
}

fn find(listing: &Listing, wanted: FileReference) -> Option<usize> {
    let record = |entry: &Entry| entry.reference.record;
    let at = listing
        .entries
        .binary_search_by_key(&wanted.record, record)
        .ok()?;
    (listing.entries[at].reference == wanted).then_some(at)
}

/// Whether a program has this file open now. `None` if Windows refuses to say.
fn is_open(path: &Path) -> Option<bool> {
    // It prints a line for each program, which starts with the number of the program.
    let answer = Command::new("fsutil.exe")
        .args(["file", "queryProcessesUsing"])
        .arg(path)
        .output()
        .ok()
        .filter(|answer| answer.status.success())?;
    Some(String::from_utf8_lossy(&answer.stdout).lines().any(|line| {
        let first = line.split_whitespace().next();
        first.is_some_and(|word| word.parse::<u32>().is_ok())
    }))
}

/// `started` is when the listing began, as a date in Windows' format. Returns the second listing.
pub fn compare<R: ReadAt>(
    volume: &Volume<R>,
    listing: &Listing,
    drive: &str,
    started: u64,
    only: &[String],
) -> Listing {
    let inside = Inside::new(listing);
    let found = walk(&inside, drive, only);
    // Windows writes changes to the disk later than it shows them. This makes it write them now.
    // It is a separate program, because this one opens the drive for reading only.
    let flushed = Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", "Write-VolumeCache -DriveLetter"])
        .arg(drive)
        .status()
        .is_ok_and(|status| status.success());
    std::thread::sleep(Duration::from_secs(10));
    let later = volume.list();
    let later_inside = Inside::new(&later);

    let mut changed = 0;
    let mut written_late = 0;
    let mut open = Vec::new();
    let mut real: BTreeMap<String, usize> = BTreeMap::new();
    for difference in &found.differences {
        let (explained, kind) = match difference {
            Difference::Fields(at, theirs, flags) => {
                let entry = &listing.entries[*at];
                let ours = Facts::listed(entry);
                let new = find(&later, entry.reference).map(|at| Facts::listed(&later.entries[at]));
                let fields = ours.differences(theirs).join(", ");
                let names = entry.names.len();
                // How long before the scan Windows says it changed, and which side is newer.
                let hours = started.saturating_sub(theirs.modified) / 36_000_000_000;
                let age = match hours {
                    0 => "under 1 hour",
                    1..24 => "1 to 24 hours",
                    _ => "over a day",
                };
                let newer = theirs.modified > ours.modified;
                let kind = format!(
                    "different {fields}; attributes {flags:#x}, {names} name(s), Windows newer {newer}, by its date {age} before"
                );
                let since = theirs.modified >= started || theirs.created >= started;
                // The disk now has what Windows said before: the listing was right about the disk.
                if !since && new == Some(*theirs) {
                    written_late += 1;
                    continue;
                }
                let explained = since || new != Some(ours);
                let path = listing.paths(entry).next().unwrap_or_default();
                let path = PathBuf::from(format!(r"{drive}:\")).join(path);
                let opened = if explained { None } else { is_open(&path) };
                if opened == Some(true) && theirs.modified > ours.modified {
                    open.push(entry.reference.record);
                    continue;
                }
                let kind = format!(
                    "{kind}, size {} and {} in Windows, open {opened:?}, record {}",
                    ours.size, theirs.size, entry.reference.record
                );
                (explained, kind)
            }
            Difference::OnlyListed(at, path) => {
                let entry = &listing.entries[*at];
                let still = find(&later, entry.reference).is_some_and(|at| {
                    let names =
                        |entry: &Entry| entry.names.iter().map(|n| n.text.clone()).collect();
                    let before: Vec<Box<str>> = names(entry);
                    before == names(&later.entries[at])
                });
                let opens = fs::symlink_metadata(path).is_ok();
                let folder = entry.is_directory;
                let (names, bytes) = inside.everything_in(*at);
                let bytes = bytes + entry.on_disk;
                let kind = format!(
                    "only in the listing; folder {folder}, {names} inside, {bytes} bytes, opens by name {opens}"
                );
                (!still, kind)
            }
            Difference::OnlyWindows(folder, name, path, flags) => {
                let now = find(&later, listing.entries[*folder].reference)
                    .is_some_and(|folder| later_inside.of(folder).any(|(_, n)| n == name));
                let gone = fs::symlink_metadata(path).is_err();
                (
                    now || gone,
                    format!("only in Windows; attributes {flags:#x}"),
                )
            }
        };
        if explained {
            changed += 1;
        } else {
            *real.entry(kind).or_default() += 1;
        }
    }

    let hidden = |folders: &[usize]| {
        folders.iter().fold((0, 0), |(names, bytes), &at| {
            let (more_names, more_bytes) = inside.everything_in(at);
            (names + more_names, bytes + more_bytes)
        })
    };
    let refused = hidden(&found.refused);
    println!("compared with Windows, by path, size, created and modified");
    println!("  the same                    {}", found.same);
    println!("  the same once opened        {}", found.same_when_opened);
    println!("  the same once written       {written_late}, all written: {flushed}");
    println!("  newer, and open in a program {}", open.len());
    println!("    their records             {open:?}");
    println!("  changed during the scan     {changed}");
    println!(
        "  really different            {}",
        real.values().sum::<usize>()
    );
    for (kind, count) in real.iter().take(100) {
        println!("    {count:>8}  {kind}");
    }
    println!("  folders that can't be read  {}", found.refused.len());
    println!("    names in them             {}", refused.0);
    println!("    bytes in them             {}", refused.1);
    println!("  NTFS's own, not compared    {}", found.ntfs_own.len());
    println!(
        "    names in them             {}",
        hidden(&found.ntfs_own).0
    );
    drop(later_inside);
    later
}

/// Where the total comes from, for comparing it with other programs.
pub fn totals<R: ReadAt>(volume: &Volume<R>, listing: &Listing) {
    let inside = Inside::new(listing);
    let (mut own, mut streams, mut each_name, mut logical) = (0, 0, 0, 0);
    for entry in &listing.entries {
        if entry.reference.record < FIRST_NORMAL_RECORD {
            own += entry.on_disk;
        }
        streams += entry
            .alternate_streams
            .iter()
            .map(|s| s.on_disk)
            .sum::<u64>();
        each_name += entry.on_disk * entry.names.len() as u64;
        if !entry.is_directory {
            logical += entry.size;
        }
    }
    if let Some(at) = listing
        .entries
        .iter()
        .position(|e| e.reference.record == EXTEND)
    {
        own += inside.everything_in(at).1;
    }

    // The parser leaves out the space that folders take for the list of what is in them.
    let cluster = u64::from(volume.boot().cluster_size);
    let mut indexes = 0;
    for folder in listing.entries.iter().filter(|e| e.is_directory) {
        let Ok(record) = volume.record(folder.reference.record) else {
            continue;
        };
        for attribute in record.attributes().flatten() {
            if let (INDEX_ALLOCATION, Content::NonResident(extent)) =
                (attribute.kind, attribute.content)
            {
                let used = extent.runs.iter().filter(|run| run.start.is_some());
                indexes += used.map(|run| run.clusters * cluster).sum::<u64>();
            }
        }
    }
    println!("total on disk               {}", listing.total_on_disk());
    println!("  of NTFS's own files       {own}");
    println!("  of alternate streams      {streams}");
    println!("  if each name counted      {each_name}");
    println!("not in the total: indexes   {indexes}");
    println!("logical size of all files   {logical}");
}
