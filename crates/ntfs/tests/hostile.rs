//! Stage 6: damaged and malicious volumes. Every case must end quickly, in an error or a partial
//! list. `memory.rs` checks how much memory they take.

mod common;

use common::Fixture;
use std::cell::Cell;
use std::collections::HashMap;
use std::io;
use std::time::{Duration, Instant};
use whatfilled_made_up::build::*;
use whatfilled_ntfs::{Entry, Error, Listing, ReadAt, UNKNOWN_LOCATION, Volume};

const ROOT: u64 = 5;
const DIRECTORY: u16 = 3; // in use, and a folder
const FILE: u16 = 1;

fn this(record: u64) -> u64 {
    reference(record, 5)
}

fn item(number: u64, parent: u64, name: &str, flags: u16) -> (u64, Vec<u8>) {
    let attributes = [dates(1, 2), file_name(1, this(parent), 3, name, 3)];
    (number, record_with(&attributes, flags, 0))
}

/// Opens a volume whose boot sector and record 0 make these claims about the MFT.
fn open_claiming(volume_clusters: u64, runs: &[u8], clusters: u64, size: u64) -> Option<Error> {
    let table = mft_record(clusters, runs, size);
    let mut image = image(&[(0, table), item(ROOT, ROOT, ".", DIRECTORY)]);
    put(&mut image, 40, &(volume_clusters * 8).to_le_bytes());
    Volume::open(image.as_slice()).err()
}

// ---- A Master File Table that lies about its size -----------------------------------------

#[test]
fn an_mft_that_goes_past_the_end_of_the_image_is_refused() {
    // 2^40 clusters, so 2^42 records, in an image of 1 MB.
    let runs = [0x16, 0, 0, 0, 0, 0, 1, MFT_CLUSTER as u8, 0];
    let error = open_claiming(1 << 50, &runs, 1 << 40, 1 << 52);
    assert!(matches!(error, Some(Error::BadRecord(_))), "{error:?}");
}

#[test]
fn an_mft_that_uses_the_same_clusters_twice_is_refused() {
    // The same 16 clusters, 50 times over. With a longer run list it could be millions.
    let mut runs = vec![0x11, 16, MFT_CLUSTER as u8];
    for _ in 1..50 {
        runs.extend([0x11, 16, 0]);
    }
    runs.push(0);
    let error = open_claiming(1 << 50, &runs, 800, 800 * 4096);
    assert!(matches!(error, Some(Error::BadRecord(_))), "{error:?}");
}

#[test]
fn an_mft_with_a_gap_is_refused_even_if_it_has_enough_clusters() {
    // 4 clusters, a gap of 4, then 12: as many real clusters as the size needs.
    let runs = [0x11, 4, MFT_CLUSTER as u8, 0x01, 4, 0x11, 12, 4, 0];
    let error = open_claiming(VOLUME_CLUSTERS, &runs, 20, 16 * 4096);
    assert!(matches!(error, Some(Error::BadRecord(_))), "{error:?}");
}

/// An image on a drive that is failing at its end.
struct BadEnd(Vec<u8>);

impl ReadAt for BadEnd {
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        let end = (MFT_CLUSTER as usize * 4096 + RECORD_COUNT as usize * RECORD_SIZE) as u64;
        if offset < end && end - 512 < offset + buf.len() as u64 {
            return Err(io::Error::other("bad sector"));
        }
        self.0.as_slice().read_at(offset, buf)
    }
}

#[test]
fn a_bad_sector_at_the_end_of_the_mft_does_not_stop_the_list() {
    let image = image(&[item(ROOT, ROOT, ".", DIRECTORY)]);
    let listing = Volume::open(BadEnd(image)).unwrap().list();
    assert_eq!(listing.entries.len(), 2); // `$MFT` and the top folder
    assert_eq!(listing.unreadable.len(), 1);
}

// ---- Attribute lists ----------------------------------------------------------------------

#[test]
fn an_attribute_that_is_listed_twice_is_refused() {
    let list = [
        list_entry(STANDARD_INFORMATION, 0, 0, this(40)),
        list_entry(FILE_NAME, 1, 0, this(40)),
        list_entry(FILE_NAME, 1, 0, this(40)),
    ];
    let attributes = [
        dates(1, 2),
        resident(ATTRIBUTE_LIST, 9, "", &list.concat()),
        file_name(1, this(ROOT), 1, "x", 3),
    ];
    let image = image(&[(40, record_with(&attributes, FILE, 0))]);
    let error = Volume::open(image.as_slice()).unwrap().file(40).err();
    assert!(matches!(error, Some(Error::BadRecord(_))), "{error:?}");
}

#[test]
fn a_long_list_shared_by_every_record_does_not_take_long() {
    // Each of 2000 records has the same list of 8000 lines. Only the first is right, or none is.
    // Before the limit, each of the two took about 20 seconds in a debug build.
    const RECORDS: u64 = 2024;
    let list_at = MFT_CLUSTER + RECORDS / 4;
    for first_is_right in [true, false] {
        let list: Vec<u8> = (0..8000u32)
            .flat_map(|line| {
                let right = first_is_right && line == 0;
                let kind = if right {
                    STANDARD_INFORMATION
                } else {
                    0x1000 + line
                };
                list_entry(kind, 0, 0, this(24))
            })
            .collect();
        let runs = [run(63, list_at as i32), vec![0]].concat();
        let size = list.len() as u64;
        let attributes = [
            dates(1, 2),
            non_resident(ATTRIBUTE_LIST, 9, "", 0..63, &runs, size),
        ];
        let record = record_with(&attributes, FILE, 0);
        let records: Vec<_> = (24..RECORDS).map(|n| (n, record.clone())).collect();
        // The list is in the last part of the table, after the records.
        let mut image = large_image(RECORDS + 64 * 4, &records);
        put(&mut image, list_at as usize * 4096, &list);

        let start = Instant::now();
        let listing = Volume::open(image.as_slice()).unwrap().list();
        let time = start.elapsed();
        assert!(listing.unreadable.len() >= 2000);
        assert!(time < Duration::from_secs(10), "{time:?}");
    }
}

// ---- Folders ------------------------------------------------------------------------------

#[test]
fn paths_longer_than_windows_allows_are_cut() {
    // 200 folders in each other, each with a name of 255 letters, and a file in the last one.
    let name = "x".repeat(255);
    let mut records = vec![item(ROOT, ROOT, ".", DIRECTORY)];
    let mut parent = ROOT;
    for number in 24..224 {
        records.push(item(number, parent, &name, DIRECTORY));
        parent = number;
    }
    records.push(item(224, parent, "file", FILE));
    let image = large_image(256, &records);
    let listing = Volume::open(image.as_slice()).unwrap().list();

    assert_eq!(listing.entries.len(), 203, "nothing is dropped");
    check(&listing);
    let depth = |record: u64| {
        let entry = entry(&listing, record);
        listing.paths(entry).next().unwrap().matches('\\').count()
    };
    // 128 names and the marks between them are 32,767 characters, which is just allowed.
    assert_eq!((depth(24), depth(24 + 127), depth(24 + 128)), (0, 127, 1));
    let file = listing.paths(entry(&listing, 224)).next().unwrap();
    assert_eq!(file, format!("{UNKNOWN_LOCATION}\\{name}\\file"));
}

fn entry(listing: &Listing, record: u64) -> &Entry {
    let mut entries = listing.entries.iter();
    entries.find(|e| e.reference.record == record).unwrap()
}

/// What must be true of every list, however damaged the volume was.
fn check(listing: &Listing) {
    for entry in &listing.entries {
        for path in listing.paths(entry) {
            // The longest folder path, a mark, and a name of 255.
            assert!(path.encode_utf16().count() <= 32_767 + 1 + 255);
        }
    }
}

// ---- The test volume, cut short -----------------------------------------------------------

/// Where the MFT of the test volume is, in bytes. It is in one piece.
fn mft_of(fixture: &Fixture) -> std::ops::Range<usize> {
    let volume = Volume::open(fixture.image.as_slice()).unwrap();
    let runs = &volume.file(0).unwrap().streams[0].runs;
    assert_eq!(runs.len(), 1);
    let start = runs[0].start.unwrap() as usize * 4096;
    start..start + runs[0].clusters as usize * 4096
}

#[test]
fn the_test_volume_cut_short_anywhere() {
    let fixture = Fixture::load("basic");
    let image = fixture.image.as_slice();
    let mft = mft_of(&fixture);
    // The only file whose attribute list is outside its record.
    let many_names = fixture.case("many-names")[0].record.unwrap();
    let full = Volume::open(image).unwrap().list();
    let full: HashMap<u64, &Entry> = full
        .entries
        .iter()
        .map(|entry| (entry.reference.record, entry))
        .collect();

    // Every length up to the first sector, every sector of the MFT and one byte either side of
    // it, and then 100 places in the rest of the volume.
    let near = |at: usize| [at - 1, at, at + 1];
    let cuts = (0..=513)
        .chain((mft.start..=mft.end).step_by(512).flat_map(near))
        .chain((0..image.len()).step_by(image.len() / 100));
    let (mut refused, mut partial) = (0, 0);
    for cut in cuts {
        let Ok(volume) = Volume::open(&image[..cut]) else {
            assert!(cut < mft.end, "refused with the whole MFT there: {cut}");
            refused += 1;
            continue;
        };
        assert!(cut >= mft.end, "opened with part of the MFT: {cut}");
        partial += 1;
        let listing = volume.list();
        assert_eq!(listing.entries.len() + listing.unreadable.len(), full.len());
        assert!(listing.unreadable.iter().all(|(n, _)| *n == many_names));
        for entry in &listing.entries {
            // The position of the parent changes if a record before it is missing.
            let expected = full[&entry.reference.record];
            assert_eq!(entry.names.len(), expected.names.len());
            assert_eq!(
                (entry.size, entry.on_disk),
                (expected.size, expected.on_disk)
            );
        }
    }
    assert!(refused > 500 && partial > 50, "{refused} and {partial}");
}

// ---- The test volume, with one byte changed -----------------------------------------------

/// An image with some bits of one byte turned over.
struct Flipped<'a> {
    image: &'a [u8],
    at: &'a Cell<usize>,
    bits: &'a Cell<u8>,
}

impl ReadAt for Flipped<'_> {
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        self.image.read_at(offset, buf)?;
        if let Some(byte) = self
            .at
            .get()
            .checked_sub(offset as usize)
            .and_then(|at| buf.get_mut(at))
        {
            *byte ^= self.bits.get();
        }
        Ok(())
    }
}

#[test]
fn every_byte_of_the_boot_sector_changed() {
    let fixture = Fixture::load("basic");
    let (at, bits) = (Cell::new(0), Cell::new(0));
    let image = Flipped {
        image: &fixture.image,
        at: &at,
        bits: &bits,
    };
    for byte in 0..512 {
        at.set(byte);
        // Every single bit of the values that are used, and one change to everything else.
        let used = matches!(byte, 3..14 | 40..56 | 64 | 510..);
        for bit in if used { 0..8 } else { 0..1 } {
            bits.set(1 << bit);
            let result = Volume::open(&image);
            match result {
                Ok(volume) => check(&volume.list()),
                Err(_) => assert!(used, "byte {byte} is not used"),
            }
        }
    }
}

#[test]
fn every_byte_of_every_record_changed() {
    let fixture = Fixture::load("basic");
    let mft = mft_of(&fixture);
    let (at, bits) = (Cell::new(0), Cell::new(0));
    let image = Flipped {
        image: &fixture.image,
        at: &at,
        bits: &bits,
    };
    let volume = Volume::open(&image).unwrap();
    let (mut read, mut refused) = (0, 0);
    for record in 0..mft.len() / 1024 {
        if volume.file(record as u64).is_err() {
            continue; // Never used, deleted, or continues another one.
        }
        for byte in 0..1024 {
            at.set(mft.start + record * 1024 + byte);
            bits.set(if byte % 2 == 0 { 0xFF } else { 0x01 });
            match volume.file(record as u64) {
                Ok(_) => read += 1,
                Err(_) => refused += 1,
            }
            // Now and then, also the whole volume, opened again in case it was record 0.
            if byte % 256 == record % 256
                && let Ok(volume) = Volume::open(&image)
            {
                check(&volume.list());
            }
        }
        bits.set(0);
    }
    assert!(read > 50_000 && refused > 5_000, "{read} and {refused}");
}
