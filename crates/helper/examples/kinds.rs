//! Measures what kind of files arrived on a live drive, and whether the list of endings says enough.
//! It goes through the admin prompt and writes nothing to the disk.
//!
//!     cargo build --release -p whatfilled-helper --bins --example kinds
//!     copy target\release\whatfilled-helper.exe target\release\examples
//!     target\release\examples\kinds.exe C
//!
//! It prints no names from the drive, only the endings that take the most space in "Other". An ending
//! that could be a piece of a name is not printed either.

use std::collections::HashMap;
use std::error::Error;
use std::hint::black_box;
use std::ops::ControlFlow;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use whatfilled_arrivals::{ByDate, Category, Period, Sum, ending};
use whatfilled_ntfs::Listing;

const DAY: u64 = 86_400 * 10_000_000;

fn main() -> Result<(), Box<dyn Error>> {
    let letter = std::env::args().nth(1).and_then(|text| text.chars().next());
    let letter = letter.unwrap_or('C');
    let listing = whatfilled_helper::read_drive(letter, || (), |_| ControlFlow::Continue(()))?;
    // Seconds from 1601, where Windows starts counting, to 1970.
    let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH)?;
    let now = (since_1970 + Duration::from_secs(11_644_473_600)).as_nanos() / 100;
    let now = u64::try_from(now)?;
    println!("files and folders {}", listing.entries.len());

    let sorted = timed("sort by date, with the kinds", || ByDate::new(&listing));
    timed("  of which the kinds", || {
        let names = listing.entries.iter().map(|entry| entry.names.first());
        names
            .map(|name| name.map_or(Category::Other, |name| Category::of_name(&name.text)))
            .collect::<Vec<_>>()
    });
    for days in [7, 30, 90] {
        let period = Period::since(now.saturating_sub(days * DAY), now);
        println!("\nthe last {days} days");
        let sums = timed("  add up", || sorted.by_category(period));
        show(&sums, sorted.total(period));
        show_other(&listing, &sorted, period);
    }
    Ok(())
}

fn show(sums: &[(Category, Sum)], total: Sum) {
    for (category, sum) in sums {
        let (words, share) = (category.words(), percent(*sum, total));
        println!("  {words:<26} {share:>5.1} %  {:>9} files", sum.files);
    }
    let gb = total.bytes as f64 / (1 << 30) as f64;
    println!(
        "  {:<26} {gb:>5.1} GB {:>9} files",
        "all of it", total.files
    );
}

/// The ten endings that take the most space in "Other".
fn show_other(listing: &Listing, sorted: &ByDate, period: Period) {
    let [_, inside, _] = sorted.split(period);
    let mut sums: HashMap<String, Sum> = HashMap::new();
    for file in inside {
        if sorted.category(file.at) == Category::Other {
            let entry = listing.entries.get(file.at);
            let name = entry.and_then(|entry| entry.names.first());
            let ending = name.and_then(|name| ending(&name.text));
            sums.entry(shown(ending)).or_default().add(file.bytes);
        }
    }
    let mut sums: Vec<_> = sums.into_iter().collect();
    sums.sort_by(|one, other| other.1.bytes.cmp(&one.1.bytes).then(one.0.cmp(&other.0)));
    println!("  the largest in Other, as a share of everything");
    let total = sorted.total(period);
    for (ending, sum) in sums.iter().take(10) {
        let share = percent(*sum, total);
        println!("    {ending:<24} {share:>5.1} %  {:>9} files", sum.files);
    }
}

/// Short, plain endings as they are. Longer ones can be a piece of a name, such as in "Letter to
/// Dr.Example".
fn shown(ending: Option<&str>) -> String {
    match ending {
        None => "(no ending)".into(),
        Some(text) if text.chars().all(|c| c.is_ascii_digit()) => "(a number)".into(),
        Some(text) if text.len() <= 10 && text.chars().all(|c| c.is_ascii_alphanumeric()) => {
            text.to_ascii_lowercase()
        }
        Some(_) => "(long or unusual)".into(),
    }
}

fn percent(part: Sum, whole: Sum) -> f64 {
    part.bytes as f64 * 100.0 / whole.bytes.max(1) as f64
}

/// Prints the longest time of five, because that is what can be felt.
fn timed<T>(what: &str, mut work: impl FnMut() -> T) -> T {
    let mut once = || {
        let started = Instant::now();
        let result = black_box(work());
        (started.elapsed(), result)
    };
    let (mut longest, mut result) = once();
    for _ in 0..4 {
        let (time, next) = once();
        longest = longest.max(time);
        result = next;
    }
    println!("{what}: {:.1} ms", longest.as_secs_f64() * 1e3);
    result
}
