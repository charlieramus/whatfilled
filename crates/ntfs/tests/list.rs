//! Stage 5: the whole volume.

mod common;

use common::Fixture;
use std::collections::BTreeMap;
use std::io;
use whatfilled_made_up::build::*;
use whatfilled_ntfs::{Entry, Error, Listing, ReadAt, UNKNOWN_LOCATION, Volume};

const ROOT: u64 = 5;
const DIRECTORY: u16 = 3; // in use, and a folder
const FILE: u16 = 1;

/// A file or folder, in the folder with this reference.
fn item(number: u64, parent: u64, name: &str, flags: u16) -> (u64, Vec<u8>) {
    let attributes = [
        dates(1, 2),
        file_name(1, parent, 3, name, 3),
        resident(DATA, 2, "", b"abc"),
    ];
    (number, record_with(&attributes, flags, 0))
}

/// `record_with` gives every record sequence 5.
fn this(record: u64) -> u64 {
    reference(record, 5)
}

fn root() -> (u64, Vec<u8>) {
    item(ROOT, this(ROOT), ".", DIRECTORY)
}

fn list(records: &[(u64, Vec<u8>)]) -> Listing {
    let image = image(records);
    Volume::open(image.as_slice()).unwrap().list()
}

/// All paths on the volume except `$MFT`, sorted.
fn all_paths(listing: &Listing) -> Vec<String> {
    let mut paths: Vec<String> = listing
        .entries
        .iter()
        .flat_map(|entry| listing.paths(entry))
        .filter(|path| !path.is_empty() && path != "$MFT")
        .collect();
    paths.sort();
    paths
}

// ---- Against Windows ----------------------------------------------------------------------

#[derive(Debug, PartialEq)]
struct Line {
    record: u64,
    size: Option<u64>,
    on_disk: Option<u64>,
    created: u64,
    /// `None` where Windows cannot tell: see `Row::first_created`.
    first_created: Option<u64>,
    modified: u64,
    names: u64,
}

#[test]
fn the_list_is_exactly_what_windows_reported() {
    let fixture = Fixture::load("basic");
    let listing = Volume::open(fixture.image.as_slice()).unwrap().list();
    assert!(listing.unreadable.is_empty(), "{:?}", listing.unreadable);

    let expected: BTreeMap<String, Line> = fixture
        .rows
        .iter()
        .filter(|row| row.kind != "gone")
        .map(|row| {
            let line = Line {
                record: row.record.unwrap(),
                size: row.size,
                on_disk: row.on_disk,
                created: row.created.unwrap(),
                first_created: row.first_created,
                modified: row.modified.unwrap(),
                names: row.names.unwrap(),
            };
            (row.path.clone(), line)
        })
        .collect();

    let mut found = BTreeMap::new();
    for entry in &listing.entries {
        for (path, name) in listing.paths(entry).zip(&entry.names) {
            // Windows does not list the top folder or NTFS's own files.
            if path.is_empty() || path.starts_with('$') {
                continue;
            }
            let streams_on_disk: u64 = entry.alternate_streams.iter().map(|s| s.on_disk).sum();
            let line = |size, on_disk, first_created| Line {
                record: entry.reference.record,
                size,
                on_disk,
                created: entry.created,
                first_created,
                modified: entry.modified,
                names: entry.names.len() as u64,
            };
            let file = |value| (!entry.is_directory).then_some(value);
            let own = line(
                file(entry.size),
                file(entry.on_disk - streams_on_disk),
                Some(name.created),
            );
            for stream in &entry.alternate_streams {
                let path = format!("{path}:{}", stream.name);
                found.insert(path, line(Some(stream.size), Some(stream.on_disk), None));
            }
            assert_eq!(found.insert(path, own), None, "listed twice");
        }
    }

    // Both ways: nothing missing, and nothing invented.
    let missing: Vec<_> = expected
        .keys()
        .filter(|p| !found.contains_key(*p))
        .collect();
    let invented: Vec<_> = found
        .keys()
        .filter(|p| !expected.contains_key(*p))
        .collect();
    assert!(missing.is_empty(), "missing: {missing:?}");
    assert!(invented.is_empty(), "invented: {invented:?}");
    for (path, line) in &expected {
        assert_eq!(&found[path], line, "{path}");
    }
}

#[test]
fn the_total_counts_each_file_once() {
    let fixture = Fixture::load("basic");
    // One row per record and stream, so that a second name adds nothing.
    let expected: BTreeMap<(u64, &str), u64> = fixture
        .rows
        .iter()
        .filter(|row| row.on_disk.is_some())
        .map(|row| {
            let stream = row.path.split_once(':').map_or("", |(_, stream)| stream);
            ((row.record.unwrap(), stream), row.on_disk.unwrap())
        })
        .collect();

    let mut listing = Volume::open(fixture.image.as_slice()).unwrap().list();
    let system: Vec<bool> = listing
        .entries
        .iter()
        .map(|entry| listing.paths(entry).any(|path| path.starts_with('$')))
        .collect();
    let mut system = system.iter();
    listing.entries.retain(|_| !system.next().unwrap());
    assert_eq!(listing.total_on_disk(), expected.values().sum::<u64>());
}

// ---- The MFT itself -----------------------------------------------------------------------

#[test]
fn an_mft_in_several_pieces() {
    // 4 clusters at 4, 4 at 100, then 8 at 50. Each cluster holds 4 records.
    let runs = [0x11, 4, 4, 0x11, 4, 96, 0x11, 8, (-50i8) as u8, 0];
    let place = |record: u64| {
        let cluster = match record / 4 {
            c @ 0..4 => 4 + c,
            c @ 4..8 => 100 + (c - 4),
            c => 50 + (c - 8),
        };
        (cluster * 4096 + record % 4 * 1024) as usize
    };
    let records = [
        root(),
        item(17, this(ROOT), "second piece", FILE),
        item(31, this(ROOT), "end of second", FILE),
        item(32, this(ROOT), "third piece", DIRECTORY),
        item(63, this(32), "last record", FILE),
    ];
    let image = image_with_mft(&records, &runs, place);
    let listing = Volume::open(image.as_slice()).unwrap().list();
    assert!(listing.unreadable.is_empty());
    assert_eq!(
        all_paths(&listing),
        [
            "end of second",
            "second piece",
            "third piece",
            "third piece\\last record"
        ]
    );
}

#[test]
fn an_mft_whose_run_list_continues_in_another_record() {
    // Record 0 describes the first 8 clusters. Record 16, inside them, describes the rest.
    let size = RECORD_COUNT * RECORD_SIZE as u64;
    let list = [
        list_entry(STANDARD_INFORMATION, 0, 0, this(0)),
        list_entry(FILE_NAME, 1, 0, this(0)),
        list_entry(DATA, 2, 0, this(0)),
        list_entry(DATA, 3, 8, this(16)),
    ];
    let table = [
        dates(1, 1),
        resident(ATTRIBUTE_LIST, 9, "", &list.concat()),
        file_name(1, this(ROOT), 1, "$MFT", 3),
        non_resident(DATA, 2, "", 0..8, &[0x11, 8, 4, 0], size),
    ];
    let rest = [non_resident(DATA, 3, "", 8..16, &[0x11, 8, 100, 0], 0)];
    let records = [
        (0, record_with(&table, FILE, 0)),
        root(),
        (16, record_with(&rest, FILE, this(0))),
        item(40, this(ROOT), "far away", FILE),
    ];
    let image = image_with_mft(&records, &[0x11, 16, 4, 0], |record| {
        let cluster = if record < 32 { 4 } else { 100 - 8 };
        cluster * 4096 + record as usize * RECORD_SIZE
    });
    let listing = Volume::open(image.as_slice()).unwrap().list();
    assert!(listing.unreadable.is_empty());
    assert_eq!(all_paths(&listing), ["far away"]);
}

#[test]
fn an_mft_with_a_gap_is_refused() {
    // Otherwise a small image could claim billions of records.
    let image = image_with_mft(&[root()], &[0x11, 4, 4, 0x01, 12, 0], |record| {
        4 * 4096 + record as usize * RECORD_SIZE
    });
    let result = Volume::open(image.as_slice());
    assert!(matches!(result.err(), Some(Error::BadRecord(_))));
}

// ---- Folders that are missing or wrong ----------------------------------------------------

#[test]
fn files_without_a_real_folder_are_kept() {
    let mut deleted = item(33, this(ROOT), "deleted folder", 2);
    put(&mut deleted.1, 16, &6u16.to_le_bytes());
    let listing = list(&[
        root(),
        item(30, this(50), "folder never existed", FILE),
        item(31, reference(32, 4), "folder was reused", FILE),
        item(32, this(ROOT), "new folder", DIRECTORY),
        deleted,
        item(34, this(33), "folder was deleted", FILE),
        item(35, this(30), "folder is a file", FILE),
        item(36, this(51), "lost folder", DIRECTORY),
        item(37, this(36), "file in lost folder", FILE),
    ]);
    let lost = |path: &str| format!("{UNKNOWN_LOCATION}\\{path}");
    assert_eq!(
        all_paths(&listing),
        [
            lost("folder is a file"),
            lost("folder never existed"),
            lost("folder was deleted"),
            lost("folder was reused"),
            lost("lost folder"),
            lost("lost folder\\file in lost folder"),
            "new folder".to_owned(),
        ]
    );
}

#[test]
fn folders_that_form_a_loop_end_up_in_the_unknown_location() {
    let listing = list(&[
        root(),
        item(30, this(31), "a", DIRECTORY),
        item(31, this(32), "b", DIRECTORY),
        item(32, this(30), "c", DIRECTORY),
        item(33, this(33), "inside itself", DIRECTORY),
        item(34, this(31), "file", FILE),
        item(35, this(ROOT), "normal", DIRECTORY),
        item(36, this(35), "file", FILE),
    ]);
    let lost = |path: &str| format!("{UNKNOWN_LOCATION}\\{path}");
    assert_eq!(
        all_paths(&listing),
        [
            lost("a"),
            lost("b"),
            lost("b\\file"),
            lost("c"),
            lost("inside itself"),
            "normal".to_owned(),
            "normal\\file".to_owned(),
        ]
    );
}

#[test]
fn a_file_without_a_name_is_kept() {
    let nameless = record_with(&[dates(1, 2), resident(DATA, 2, "", b"abc")], FILE, 0);
    let listing = list(&[root(), (12, nameless.clone()), (30, nameless)]);
    // Record 12 is one that NTFS reserves without a name.
    let expected = format!("{UNKNOWN_LOCATION}\\<record 30 has no name>");
    assert_eq!(all_paths(&listing), [expected]);
}

// ---- Counting -----------------------------------------------------------------------------

#[test]
fn a_file_with_two_names_is_listed_once() {
    let attributes = [
        dates(1, 2),
        file_name(1, this(ROOT), 3, "one", 3),
        file_name(2, this(30), 3, "two", 3),
        non_resident(DATA, 3, "", 0..2, &[0x11, 2, 0x40, 0], 8000),
    ];
    let listing = list(&[
        root(),
        item(30, this(ROOT), "folder", DIRECTORY),
        (31, record_with(&attributes, FILE, 0)),
    ]);
    assert_eq!(all_paths(&listing), ["folder", "folder\\two", "one"]);
    let matches = |entry: &&Entry| entry.reference.record == 31;
    assert_eq!(listing.entries.iter().filter(matches).count(), 1);
    // The MFT itself takes 16 clusters.
    assert_eq!(listing.total_on_disk(), (2 + 16) * 4096);
}

#[test]
fn unreadable_records_are_reported() {
    let mut image = image(&[
        root(),
        item(30, this(ROOT), "torn", FILE),
        item(31, this(ROOT), "BAAD", FILE),
        item(32, this(ROOT), "good", FILE),
        item(33, this(ROOT), "deleted", 0),
        (34, record_with(&[], FILE, 0)),
    ]);
    let at = |record: usize| MFT_CLUSTER as usize * 4096 + record * RECORD_SIZE;
    image[at(30) + 510] ^= 1;
    put(&mut image, at(31), b"BAAD");
    let listing = Volume::open(image.as_slice()).unwrap().list();
    assert_eq!(all_paths(&listing), ["good"]);
    let found: Vec<u64> = listing.unreadable.iter().map(|(n, _)| *n).collect();
    assert_eq!(found, [30, 31, 34]);
    assert!(matches!(
        listing.unreadable[0].1,
        Error::TornRecord { block: 0 }
    ));
    assert!(matches!(listing.unreadable[1].1, Error::BadSignature(_)));
}

/// An image with one sector that cannot be read, like a failing disk.
struct BadSector(Vec<u8>, u64);

impl ReadAt for BadSector {
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        if offset < self.1 + 512 && self.1 < offset + buf.len() as u64 {
            return Err(io::Error::other("bad sector"));
        }
        self.0.as_slice().read_at(offset, buf)
    }
}

#[test]
fn one_bad_sector_costs_one_record() {
    let image = image(&[
        root(),
        item(30, this(ROOT), "before", FILE),
        item(31, this(ROOT), "on the bad sector", FILE),
        item(32, this(ROOT), "after", FILE),
    ]);
    let bad = MFT_CLUSTER * 4096 + 31 * 1024 + 512;
    let listing = Volume::open(BadSector(image, bad)).unwrap().list();
    assert_eq!(all_paths(&listing), ["after", "before"]);
    assert_eq!(listing.unreadable.len(), 1);
    assert!(matches!(listing.unreadable[0], (31, Error::Io(_))));
}

#[test]
fn it_says_how_far_it_is_and_can_be_stopped() {
    let image = large_image(5000, &[]);
    let volume = Volume::open(image.as_slice()).unwrap();
    let mut heard = Vec::new();
    let whole = volume.list_while(|done, total| {
        heard.push((done, total));
        true
    });
    assert_eq!(whole.unwrap().entries, volume.list().entries);
    let expected = [0, 1024, 2048, 3072, 4096].map(|done| (done, 5000));
    assert_eq!(heard, expected);
    assert!(volume.list_while(|done, _| done < 2048).is_none());
}
