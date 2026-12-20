//! How much memory the list takes, also for a malicious volume.
//!
//! This file has a single test, because the memory of the whole process is counted.

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use whatfilled_made_up::build::*;
use whatfilled_ntfs::Volume;

static NOW: AtomicUsize = AtomicUsize::new(0);
static MOST: AtomicUsize = AtomicUsize::new(0);

/// The normal allocator, but it keeps count.
struct Counting;

// SAFETY: every call is passed on unchanged to the system's allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = NOW.fetch_add(layout.size(), Relaxed) + layout.size();
        MOST.fetch_max(now, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        NOW.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// The most memory in use at once while listing this image, without the image itself.
fn memory_to_list(image: &[u8]) -> usize {
    let before = NOW.load(Relaxed);
    MOST.store(before, Relaxed);
    if let Ok(volume) = Volume::open(image) {
        volume.list();
    }
    MOST.load(Relaxed) - before
}

const LIST_CLUSTER: usize = 0x60;

/// A file whose attribute list is stored outside the record.
fn with_list(list: &[Vec<u8>], others: &[Vec<u8>], claimed_size: Option<u64>) -> Vec<u8> {
    let bytes = list.concat();
    let size = claimed_size.unwrap_or(bytes.len() as u64);
    let clusters = size.div_ceil(4096);
    let runs = [run(clusters as u32, LIST_CLUSTER as i32), vec![0]].concat();
    let mut attributes = vec![
        dates(1, 2),
        non_resident(ATTRIBUTE_LIST, 9, "", 0..clusters, &runs, size),
    ];
    attributes.extend_from_slice(others);
    let mut image = image(&[(40, record_with(&attributes, 1, 0))]);
    put(&mut image, LIST_CLUSTER * 4096, &bytes);
    image
}

/// A volume with this many normal files in one folder.
fn normal(files: u64) -> Vec<u8> {
    let name = |text: &str, flags| {
        let name = file_name(1, reference(5, 5), 1, text, 3);
        let data = non_resident(DATA, 2, "", 0..1, &[0x11, 1, 1, 0], 4000);
        record_with(&[dates(1, 2), name, data], flags, 0)
    };
    let mut records = vec![(5, name(".", 3))];
    records.extend((24..24 + files).map(|n| (n, name(&format!("a normal name {n:06}.txt"), 1))));
    large_image((24 + files).next_multiple_of(4), &records)
}

#[test]
fn memory_stays_low() {
    malicious_volumes_cannot_use_much_memory();

    // Compared with each other, so that only what each file adds is counted.
    let (few, many) = (10_000, 30_000);
    let more = memory_to_list(&normal(many)) - memory_to_list(&normal(few));
    let per_file = more / (many - few) as usize;
    println!("each normal file: {per_file} bytes");
    assert!(per_file <= 250, "each file takes {per_file} bytes");
}

fn malicious_volumes_cannot_use_much_memory() {
    let this = reference(40, 5);

    // The same contents, in 300 pieces, listed 8000 times.
    let mut runs = [0x11, 1, 0x40].to_vec();
    runs.extend([0x01, 1].repeat(299));
    runs.push(0);
    let data = non_resident(DATA, 2, "", 0..300, &runs, 4096);
    let repeated = vec![list_entry(DATA, 2, 0, this); 8000];

    // The same, with a name of 255 letters.
    let name = file_name(1, reference(5, 5), 1, &"\u{FFFF}".repeat(255), 3);
    let names = vec![list_entry(FILE_NAME, 1, 0, this); 8000];

    // Millions of records in the table, and a table that repeats one part of the image.
    let claims = |clusters: u32, runs: &[u8]| {
        let size = u64::from(clusters) * 4096;
        let table = mft_record(u64::from(clusters), runs, size);
        let mut image = image(&[(0, table)]);
        put(&mut image, 40, &(1u64 << 50).to_le_bytes());
        image
    };
    let past_the_end = [run(1 << 20, MFT_CLUSTER as i32), vec![0]].concat();
    let mut repeats = run(200, MFT_CLUSTER as i32);
    for _ in 1..60 {
        repeats.extend(run(200, 0));
    }
    repeats.push(0);

    // 2000 files, each with as many pieces as fit in a record. In memory a piece takes 12 times
    // as much space as on disk, so all of them together would be 18 MB.
    let mut pieces = [0x01, 1].repeat(380);
    pieces.push(0);
    let pieces = non_resident(DATA, 2, "", 0..380, &pieces, 0);
    let pieces = record_with(&[dates(1, 2), pieces], 1, 0);
    let files: Vec<_> = (24..2024).map(|n| (n, pieces.clone())).collect();

    let cases = [
        ("files in many pieces", large_image(2024, &files)),
        (
            "contents listed again and again",
            with_list(&repeated, &[data], None),
        ),
        (
            "name listed again and again",
            with_list(&names, &[name], None),
        ),
        ("list of 4 GB", with_list(&[], &[], Some(1 << 32))),
        ("table past the end", claims(1 << 20, &past_the_end)),
        ("table that repeats", claims(60 * 200, &repeats)),
    ];
    // Reading takes one part of 1 MB at a time, and an attribute list is at most 256 KB.
    let allowed = 3 * 1024 * 1024;
    let mut too_much = Vec::new();
    for (case, image) in &cases {
        let used = memory_to_list(image);
        println!("{case}: {} KB", used / 1024);
        if used > allowed {
            too_much.push(case);
        }
    }
    assert!(too_much.is_empty(), "{too_much:?}");
}
