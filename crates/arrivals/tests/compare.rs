//! The comparison of two readings, on made-up volumes that are read twice.

use std::collections::BTreeMap;

use whatfilled_arrivals::*;
use whatfilled_made_up::build::*;
use whatfilled_ntfs::{Entry, Error, FileReference, Listing, Name, Volume};

const ROOT: u64 = 5;
const CLUSTER: u64 = 4096;
/// After the Master File Table of `image`, which ends at cluster 20 of 256.
const FIRST_FREE_CLUSTER: u64 = 20;
const DIRECTORY: u16 = 3; // in use, and a folder
const FILE: u16 = 1;

/// The records of a volume, which a test changes between two readings.
#[derive(Clone)]
struct Disk {
    records: BTreeMap<u64, Vec<u8>>,
    next_cluster: u64,
}

impl Disk {
    /// A volume with only its top folder, and a folder `a` at record 30.
    fn new() -> Disk {
        let mut disk = Disk {
            records: BTreeMap::new(),
            next_cluster: FIRST_FREE_CLUSTER,
        };
        disk.folder(ROOT, ROOT, ".");
        disk.folder(30, ROOT, "a");
        disk
    }

    fn folder(&mut self, record: u64, parent: u64, name: &str) {
        let attributes = [dates(1, 1), file_name(1, reference(parent, 5), 1, name, 3)];
        let bytes = record_with(&attributes, DIRECTORY, 0);
        self.records.insert(record, bytes);
    }

    /// A file of this many clusters, in the folder with this record.
    fn file(&mut self, record: u64, parent: u64, name: &str, clusters: u64) {
        self.file_with(record, 5, &[(parent, name)], &[("", clusters)], 1);
    }

    /// `streams` are the name and the clusters of each, `""` for the normal contents.
    fn file_with(
        &mut self,
        record: u64,
        sequence: u16,
        names: &[(u64, &str)],
        streams: &[(&str, u64)],
        modified: u64,
    ) {
        let mut attributes = vec![dates(1, modified)];
        for (id, (parent, name)) in (1..).zip(names) {
            attributes.push(file_name(id, reference(*parent, 5), 1, name, 3));
        }
        for (name, clusters) in streams {
            let id = attributes.len() as u16;
            let start = self.next_cluster;
            self.next_cluster += clusters;
            assert!(self.next_cluster <= VOLUME_CLUSTERS, "the volume is full");
            let runs = [run(*clusters as u32, start as i32), vec![0]].concat();
            let size = clusters * CLUSTER;
            attributes.push(non_resident(DATA, id, name, 0..*clusters, &runs, size));
        }
        let mut bytes = record_with(&attributes, FILE, 0);
        put(&mut bytes, 16, &sequence.to_le_bytes());
        self.records.insert(record, bytes);
    }

    fn remove(&mut self, record: u64) {
        self.records.remove(&record);
    }

    fn list(&self) -> Listing {
        let records: Vec<(u64, Vec<u8>)> = self.records.clone().into_iter().collect();
        let image = image(&records);
        let listing = Volume::open(image.as_slice()).unwrap().list();
        assert!(listing.unreadable.is_empty(), "{:?}", listing.unreadable);
        listing
    }
}

/// Reads `first`, keeps it small, and compares `second` with it.
fn compare_disks(first: &Disk, second: &Disk) -> (Comparison, Listing) {
    let before = Before::new(&first.list());
    let listing = second.list();
    let result = compare(&before, &listing);
    check(&result);
    (result, listing)
}

/// What is always true of an answer.
fn check(result: &Comparison) {
    for changes in [&result.new, &result.grew, &result.shrank] {
        let bytes: u64 = changes.files.iter().map(|change| change.bytes).sum();
        assert_eq!(bytes, changes.total.bytes);
        assert_eq!(changes.files.len() as u64, changes.total.files);
        let sizes: Vec<u64> = changes.files.iter().map(|change| change.bytes).collect();
        assert!(
            sizes.is_sorted_by(|a, b| a >= b),
            "largest first: {sizes:?}"
        );
    }
    let bytes: u64 = result.gone.folders.iter().map(|gone| gone.sum.bytes).sum();
    assert_eq!(bytes, result.gone.total.bytes);
    let files: u64 = result.gone.folders.iter().map(|gone| gone.sum.files).sum();
    assert_eq!(files, result.gone.total.files);
}

/// The path of each file, and its change.
fn paths(listing: &Listing, changes: &Changes) -> Vec<(String, u64)> {
    let path = |at: usize| listing.paths(&listing.entries[at]).next().unwrap();
    let files = changes.files.iter();
    files
        .map(|change| (path(change.at), change.bytes))
        .collect()
}

/// The path of each folder that something is gone from, and how much.
fn gone(listing: &Listing, result: &Comparison) -> Vec<(Option<String>, Sum)> {
    let folders = result.gone.folders.iter();
    folders
        .map(|gone| {
            let path = gone
                .at
                .map(|at| listing.paths(&listing.entries[at]).next().unwrap());
            (path, gone.sum)
        })
        .collect()
}

fn sum(files: u64, clusters: u64) -> Sum {
    Sum {
        files,
        bytes: clusters * CLUSTER,
    }
}

fn is_empty(result: &Comparison) -> bool {
    let changes = [&result.new, &result.grew, &result.shrank];
    changes.iter().all(|changes| changes.files.is_empty()) && result.gone.folders.is_empty()
}

/// A volume with two files in `a`: `old.bin` of 4 clusters at record 40, and `keep.txt` of 1 at 41.
fn with_two_files() -> Disk {
    let mut disk = Disk::new();
    disk.file(40, 30, "old.bin", 4);
    disk.file(41, 30, "keep.txt", 1);
    disk
}

#[test]
fn no_change_at_all() {
    let disk = with_two_files();
    let (result, _) = compare_disks(&disk, &disk);
    assert!(is_empty(&result), "{result:?}");
    assert_eq!(result.unknown, 0);
}

#[test]
fn a_new_file() {
    let first = with_two_files();
    let mut second = first.clone();
    second.file(42, 30, "new.bin", 3);
    let (result, listing) = compare_disks(&first, &second);
    assert_eq!(result.new.total, sum(1, 3));
    assert_eq!(
        paths(&listing, &result.new),
        [("a\\new.bin".into(), 3 * CLUSTER)]
    );
    assert!(result.grew.files.is_empty() && result.gone.folders.is_empty());
}

#[test]
fn a_gone_file_is_shown_by_its_folder() {
    let first = with_two_files();
    let mut second = first.clone();
    second.remove(40);
    let (result, listing) = compare_disks(&first, &second);
    assert_eq!(result.gone.total, sum(1, 4));
    assert_eq!(gone(&listing, &result), [(Some("a".into()), sum(1, 4))]);
    assert!(result.new.files.is_empty());
}

#[test]
fn a_file_that_grew_or_shrank_counts_by_the_difference() {
    let first = with_two_files();
    let mut grew = first.clone();
    grew.file(40, 30, "old.bin", 9);
    let (result, listing) = compare_disks(&first, &grew);
    assert_eq!(
        paths(&listing, &result.grew),
        [("a\\old.bin".into(), 5 * CLUSTER)]
    );
    assert!(result.new.files.is_empty() && result.shrank.files.is_empty());

    let (result, listing) = compare_disks(&grew, &first);
    assert_eq!(
        paths(&listing, &result.shrank),
        [("a\\old.bin".into(), 5 * CLUSTER)]
    );
    assert!(result.gone.folders.is_empty() && result.grew.files.is_empty());
}

#[test]
fn a_new_date_alone_is_no_change() {
    let first = with_two_files();
    let mut second = first.clone();
    second.file_with(40, 5, &[(30, "old.bin")], &[("", 4)], 999);
    let (result, _) = compare_disks(&first, &second);
    assert!(is_empty(&result), "{result:?}");
}

#[test]
fn a_rename_or_a_move_is_no_change() {
    let first = with_two_files();
    let mut renamed = first.clone();
    renamed.file(40, 30, "renamed.bin", 4);
    let (result, _) = compare_disks(&first, &renamed);
    assert!(is_empty(&result), "renamed: {result:?}");

    let mut moved = first.clone();
    moved.folder(31, ROOT, "b");
    moved.file(40, 31, "old.bin", 4);
    let (result, _) = compare_disks(&first, &moved);
    assert!(is_empty(&result), "moved: {result:?}");
}

#[test]
fn a_record_used_again_is_gone_and_new() {
    let first = with_two_files();
    let mut second = first.clone();
    // Same record, same name, same size: but NTFS gave it a new sequence number.
    second.file_with(40, 6, &[(30, "old.bin")], &[("", 4)], 1);
    let (result, listing) = compare_disks(&first, &second);
    assert_eq!(
        paths(&listing, &result.new),
        [("a\\old.bin".into(), 4 * CLUSTER)]
    );
    assert_eq!(gone(&listing, &result), [(Some("a".into()), sum(1, 4))]);
}

#[test]
fn a_file_with_two_names_counts_once() {
    let first = with_two_files();
    let mut second = first.clone();
    second.folder(31, ROOT, "b");
    second.file_with(42, 5, &[(30, "one"), (31, "two")], &[("", 3)], 1);
    let (result, _) = compare_disks(&first, &second);
    assert_eq!(result.new.total, sum(1, 3));

    // And when it is gone, it is gone from the folder of its first name.
    let (result, listing) = compare_disks(&second, &first);
    assert_eq!(gone(&listing, &result), [(Some("a".into()), sum(1, 3))]);
}

#[test]
fn an_alternate_stream_counts_with_its_file() {
    let first = with_two_files();
    let mut second = first.clone();
    second.file_with(
        41,
        5,
        &[(30, "keep.txt")],
        &[("", 1), ("Zone.Identifier", 2)],
        1,
    );
    let (result, listing) = compare_disks(&first, &second);
    assert_eq!(
        paths(&listing, &result.grew),
        [("a\\keep.txt".into(), 2 * CLUSTER)]
    );
    assert!(result.new.files.is_empty());
}

#[test]
fn files_of_a_gone_folder_are_shown_by_the_nearest_folder_that_is_still_there() {
    let mut first = with_two_files();
    first.folder(31, 30, "b");
    first.folder(32, 31, "c");
    first.file(42, 31, "x", 2);
    first.file(43, 32, "y", 3);

    // a\b and a\b\c are gone, with everything in them.
    let mut second = with_two_files();
    second.next_cluster = first.next_cluster;
    let (result, listing) = compare_disks(&first, &second);
    assert_eq!(gone(&listing, &result), [(Some("a".into()), sum(2, 5))]);

    // a is gone too: up to the top folder, whose path is empty.
    second.remove(30);
    second.remove(40);
    second.remove(41);
    let (result, listing) = compare_disks(&first, &second);
    assert_eq!(gone(&listing, &result), [(Some(String::new()), sum(4, 10))]);
}

#[test]
fn every_kind_at_once() {
    let first = with_two_files();
    let mut second = first.clone();
    second.file(40, 30, "old.bin", 1); // shrank by 3
    second.remove(41); // gone: 1
    second.file(42, ROOT, "new.bin", 5); // new: 5
    let (result, listing) = compare_disks(&first, &second);
    assert_eq!(
        paths(&listing, &result.new),
        [("new.bin".into(), 5 * CLUSTER)]
    );
    assert_eq!(
        paths(&listing, &result.shrank),
        [("a\\old.bin".into(), 3 * CLUSTER)]
    );
    assert_eq!(gone(&listing, &result), [(Some("a".into()), sum(1, 1))]);
    assert!(result.grew.files.is_empty());
}

// ---- Memory -------------------------------------------------------------------------------

#[test]
fn a_reading_is_kept_in_24_bytes_for_each_file_and_folder() {
    let mut disk = with_two_files();
    for record in 50..60 {
        disk.file(record, 30, &format!("{record}"), 1);
    }
    let listing = disk.list();
    let before = Before::new(&listing);
    assert_eq!(before.len(), listing.entries.len());
    assert_eq!(before.memory(), 24 * listing.entries.len());
}

// ---- Nonsense -----------------------------------------------------------------------------

/// A file or folder, made by hand, as nothing on a disk would be.
fn entry(
    record: u64,
    sequence: u16,
    is_directory: bool,
    parent: Option<usize>,
    on_disk: u64,
) -> Entry {
    Entry {
        reference: FileReference { record, sequence },
        is_directory,
        created: 1,
        modified: 1,
        names: [Name {
            text: "x".into(),
            created: 1,
            parent,
        }]
        .into(),
        size: on_disk,
        on_disk,
        alternate_streams: Box::default(),
    }
}

fn listing(entries: Vec<Entry>) -> Listing {
    Listing {
        entries,
        unreadable: Vec::new(),
    }
}

#[test]
fn empty_and_unrelated_readings_give_an_answer() {
    let disk = with_two_files().list();
    let empty = listing(Vec::new());

    let result = compare(&Before::new(&empty), &disk);
    check(&result);
    assert_eq!(result.new.total.files, 3); // $MFT and the two files.

    let result = compare(&Before::new(&disk), &empty);
    check(&result);
    assert_eq!(result.gone.total.files, 3);
    assert_eq!(result.gone.folders[0].at, None); // Not even the top folder is there.

    let result = compare(&Before::default(), &empty);
    assert!(is_empty(&result));
}

#[test]
fn nonsense_gives_an_answer() {
    // Folders inside each other, parents that don't exist, a record twice, a file that was a
    // folder, sizes that can't be, and a record number too large for the disk.
    let first = listing(vec![
        entry(5, 1, true, None, 0),
        entry(30, 1, true, Some(2), 0),
        entry(31, 1, true, Some(1), 0),
        entry(40, 1, false, Some(2), 7),
        entry(41, 1, false, Some(99), u64::MAX),
        entry(42, 1, true, Some(0), 0),
        entry(1 << 50, 1, false, Some(0), 1),
    ]);
    let second = listing(vec![
        entry(5, 1, true, Some(0), 0),
        entry(42, 1, false, Some(7), 3),
        entry(42, 1, false, None, 3),
        entry(41, 1, false, Some(0), 0),
        entry(1 << 50, 1, false, Some(0), 1),
    ]);
    for (first, second) in [(&first, &second), (&second, &first), (&first, &first)] {
        let result = compare(&Before::new(first), second);
        check(&result);
    }
    let result = compare(&Before::new(&first), &second);
    // 40 was in a loop of folders, which are both gone: it is gone from the top folder.
    assert!(
        result
            .gone
            .folders
            .iter()
            .any(|gone| gone.at == Some(0) && gone.sum.files == 1)
    );
    // 41 shrank from as large as a number can be.
    assert_eq!(result.shrank.total.files, 1);
    // 42 was a folder, and is a file twice now.
    assert_eq!(result.new.total, Sum { files: 2, bytes: 6 });
    assert_eq!(result.unknown, 1);
}

#[test]
fn records_that_could_not_be_read_are_neither_new_nor_gone() {
    let mut first = listing(vec![
        entry(5, 1, true, None, 0),
        entry(40, 1, false, Some(0), 9),
    ]);
    first.unreadable.push((41, Error::BadRecord("made up")));
    let mut second = listing(vec![
        entry(5, 1, true, None, 0),
        entry(41, 1, false, Some(0), 9),
    ]);
    second.unreadable.push((40, Error::BadRecord("made up")));
    let result = compare(&Before::new(&first), &second);
    check(&result);
    assert!(is_empty(&result), "{result:?}");
    assert_eq!(result.unknown, 2);
}
