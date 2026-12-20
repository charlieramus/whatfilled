//! Measures how long everything takes for a made-up drive with 2 million files and folders, and how
//! much memory it needs:
//!
//!     cargo run --release -p whatfilled-view --example speed

use std::alloc::{GlobalAlloc, Layout as Memory, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

use whatfilled_arrivals::Period;
use whatfilled_ntfs::{Entry, FileReference, Listing, Name};
use whatfilled_view::{Canvas, Item, View};

static NOW: AtomicUsize = AtomicUsize::new(0);
static MOST: AtomicUsize = AtomicUsize::new(0);

/// The normal allocator, but it keeps count.
struct Counting;

// SAFETY: every call is passed on unchanged to the system's allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Memory) -> *mut u8 {
        let now = NOW.fetch_add(layout.size(), Relaxed) + layout.size();
        MOST.fetch_max(now, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Memory) {
        NOW.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

const ENTRIES: usize = 2_000_000;
const DAY: u64 = 24 * 36_000_000_000;
const DAYS: u64 = 1000;

fn main() {
    let listing = drive();
    let mb = |bytes: usize| bytes / (1 << 20);
    let before = NOW.load(Relaxed);
    println!("the list: {} MB", mb(before));
    MOST.store(before, Relaxed);
    let start = Instant::now();
    let view = View::new(listing);
    println!("prepare: {:.0} ms", start.elapsed().as_secs_f64() * 1000.0);
    println!("  adds {} MB", mb(NOW.load(Relaxed) - before));
    println!(
        "  at most {} MB for a moment",
        mb(MOST.load(Relaxed) - before)
    );

    let canvas = Canvas {
        width: 1920.0,
        height: 1080.0,
        title: 18.0,
        edge: 1.0,
    };
    let days: Vec<u64> = (0..DAYS).map(|day| day * DAY).collect();
    let now = DAYS * DAY;
    timed("timeline", 5, || view.timeline(&days, now));
    let layout = timed("layout", 5, || view.layout(Item::Drive, canvas));
    let Some(layout) = layout else { return };
    println!("  {} blocks", layout.blocks.len());
    for (name, from, until) in [
        ("7 days", DAYS - 7, DAYS),
        ("30 days", DAYS - 30, DAYS),
        ("half of the time", DAYS / 2, DAYS),
        ("a quarter in the middle", DAYS / 4, DAYS / 2),
        ("all", 0, DAYS),
    ] {
        let period = Period {
            from: from * DAY,
            until: until * DAY,
            now,
        };
        println!("{name}: {} files", view.total(period).files);
        timed("  light and total", 9, || {
            (view.light(&layout, period), view.total(period))
        });
        timed("  both answers as lists", 3, || {
            (view.arrived(period), view.may_have_grown(period))
        });
    }
}

/// Prints the longest time, because that is what can be felt.
fn timed<T>(name: &str, times: u32, mut work: impl FnMut() -> T) -> T {
    let mut longest = 0.0_f64;
    let mut result = None;
    for _ in 0..times {
        let start = Instant::now();
        result = Some(black_box(work()));
        longest = longest.max(start.elapsed().as_secs_f64() * 1000.0);
    }
    println!("{name}: {longest:.1} ms");
    match result {
        Some(result) => result,
        None => unreachable!("it runs at least once"),
    }
}

/// One folder for about eight files, up to ten deep, as on a normal drive.
fn drive() -> Listing {
    let mut number = 1_u64;
    let mut random = |below: u64| {
        number = number
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (number >> 33) % below
    };
    let mut folders: Vec<(usize, u8)> = vec![(0, 0)];
    let mut entries = Vec::with_capacity(ENTRIES);
    for at in 0..ENTRIES {
        let is_directory = at % 8 == 0;
        // Files are mostly near others that were made at the same time.
        let recent = folders.len().saturating_sub(5000) as u64;
        let pick = if random(10) == 0 {
            random(folders.len() as u64)
        } else {
            recent + random(folders.len() as u64 - recent)
        };
        let (parent, depth) = folders[pick as usize];
        let parent = (at > 0).then_some(parent);
        if is_directory && at > 0 && depth < 10 {
            folders.push((at, depth + 1));
        }
        let date = random(DAYS) * DAY + random(86_400) * 10_000_000;
        let on_disk = match random(1000) {
            0 => 50 << 20,
            1..100 => random(4 << 20),
            _ => random(64 << 10),
        };
        entries.push(Entry {
            reference: FileReference {
                record: if at == 0 { 5 } else { 100 + at as u64 },
                sequence: 1,
            },
            is_directory,
            created: date,
            modified: date,
            names: [Name {
                text: format!("a normal name {at}").into(),
                created: date,
                parent,
            }]
            .into(),
            size: on_disk,
            on_disk: if is_directory { 0 } else { on_disk },
            alternate_streams: Box::default(),
        });
    }
    Listing {
        entries,
        unreadable: Vec::new(),
    }
}
