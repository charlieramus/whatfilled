//! Writes the inputs that the fuzzer starts from, taken from the test volume:
//!
//!     cargo run --manifest-path crates/ntfs/fuzz/Cargo.toml --bin seeds
//!
//! They go to `corpus/<target>` beside this file, where cargo-fuzz looks for them.

#[allow(dead_code)]
#[path = "../tests/common/build.rs"]
mod build;

use build::*;
use flate2::read::GzDecoder;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use whatfilled_ntfs::Volume;

/// Records in the small volume: enough for NTFS's own files and most of the made-up ones.
const RECORDS: usize = 64;
const CLUSTER: usize = 4096;
/// The record of `names\\many` in the fixture's manifest.
const MANY_NAMES: u64 = 47;

fn main() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut image = Vec::new();
    GzDecoder::new(File::open(here.join("../tests/fixtures/basic.ntfs.gz")).unwrap())
        .read_to_end(&mut image)
        .unwrap();
    let volume = Volume::open(image.as_slice()).unwrap();
    assert_eq!(volume.boot().record_size as usize, RECORD_SIZE);
    assert_eq!(volume.boot().cluster_size as usize, CLUSTER);
    let table = &image[volume.boot().mft_offset().unwrap() as usize..];

    let save = |target: &str, name: &str, bytes: &[u8]| {
        let folder = here.join("corpus").join(target);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(name), bytes).unwrap();
    };

    let last = volume.list().entries.last().unwrap().reference.record as usize;
    for (number, raw) in table.chunks_exact(RECORD_SIZE).take(last + 1).enumerate() {
        if !raw.starts_with(b"FILE") {
            continue;
        }
        save("record", &format!("record-{number}"), raw);
        let record = volume.record(number as u64).unwrap();
        let mut at = record.first_attribute as usize;
        while let Some(length) = attribute_length(&record.bytes[at..]) {
            let attribute = &record.bytes[at..at + length];
            if attribute[8] == 1 {
                let start = usize::from(u16::from_le_bytes([attribute[32], attribute[33]]));
                save(
                    "runs",
                    &format!("record-{number}-{at}"),
                    &attribute[start..],
                );
            }
            at += length;
        }
    }

    save("volume", "fixture", &small_volume(&image, table));
    save("volume", "split", &split_volume());
}

/// `None` at the end mark.
fn attribute_length(bytes: &[u8]) -> Option<usize> {
    let number = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    (number(0) != u32::MAX).then(|| number(4) as usize)
}

/// The fixture is 32 MB, which is far too slow to fuzz. This keeps the boot sector and the first
/// records, and moves them together.
fn small_volume(image: &[u8], table: &[u8]) -> Vec<u8> {
    let clusters = RECORDS * RECORD_SIZE / CLUSTER;
    let mut small = image[..CLUSTER].to_vec();
    put(&mut small, 48, &1u64.to_le_bytes());

    // Record 0 says where the table is. The parts changed here are not at the end of a block,
    // so its fixups stay right.
    let mut first = table[..RECORD_SIZE].to_vec();
    let mut at = usize::from(u16::from_le_bytes([first[20], first[21]]));
    while first[at] != DATA as u8 {
        at += attribute_length(&first[at..]).unwrap();
    }
    let runs = at + usize::from(first[at + 32]);
    assert!(runs + 4 < 510);
    put(&mut first, at + 24, &(clusters as u64 - 1).to_le_bytes());
    for size in [40, 48, 56] {
        put(
            &mut first,
            at + size,
            &((RECORDS * RECORD_SIZE) as u64).to_le_bytes(),
        );
    }
    put(&mut first, runs, &[0x11, clusters as u8, 1, 0]);

    small.extend(first);
    small.extend(&table[RECORD_SIZE..RECORDS * RECORD_SIZE]);
    // Only the file with 30 names is lost: its attribute list is outside this part of the image.
    let listing = Volume::open(small.as_slice()).unwrap().list();
    let lost: Vec<u64> = listing
        .unreadable
        .iter()
        .map(|(record, _)| *record)
        .collect();
    assert_eq!(lost, [MANY_NAMES], "{:?}", listing.unreadable);
    small
}

/// A hand-built volume with a file that continues in another record, which the first records of
/// the fixture do not have.
fn split_volume() -> Vec<u8> {
    let this = |record| reference(record, 5);
    let list = [
        list_entry(STANDARD_INFORMATION, 0, 0, this(8)),
        list_entry(DATA, 2, 0, this(8)),
        list_entry(DATA, 7, 2, this(9)),
        list_entry(FILE_NAME, 8, 0, this(9)),
    ];
    let own = [
        dates(1, 2),
        resident(ATTRIBUTE_LIST, 9, "", &list.concat()),
        non_resident(DATA, 2, "", 0..2, &[0x11, 2, 0x40, 0], 20_000),
    ];
    let other = [
        file_name(8, this(6), 1, "split", 3),
        non_resident(DATA, 7, "", 2..5, &[0x11, 3, 0x50, 0], 0),
    ];
    let folder = |parent, name| record_with(&[dates(1, 2), file_name(1, parent, 1, name, 3)], 3, 0);
    let mut image = image(&[
        (5, folder(this(5), ".")),
        (6, folder(this(5), "folder")),
        (8, record_with(&own, 1, 0)),
        (9, record_with(&other, 1, this(8))),
    ]);
    // Nothing after the Master File Table is ever read.
    image.truncate(MFT_CLUSTER as usize * CLUSTER + RECORD_COUNT as usize * RECORD_SIZE);
    let listing = Volume::open(image.as_slice()).unwrap().list();
    assert!(listing.unreadable.is_empty(), "{:?}", listing.unreadable);
    image
}
