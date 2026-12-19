//! How the created dates that NTFS keeps differ from each other. Prints counts, and no names except
//! those in a folder that was asked for.

use whatfilled_ntfs::{Entry, Listing};

const SECOND: u64 = 10_000_000;
const DAY: u64 = 86_400 * SECOND;
const STEPS: [(&str, u64); 7] = [
    ("under 2 seconds", 2 * SECOND),
    ("under 1 hour", 3600 * SECOND),
    ("under 1 day", DAY),
    ("under 7 days", 7 * DAY),
    ("under 30 days", 30 * DAY),
    ("under 1 year", 365 * DAY),
    ("more", u64::MAX),
];

#[derive(Default, Clone, Copy)]
struct Sum {
    files: u64,
    bytes: u64,
}

impl Sum {
    fn add(&mut self, entry: &Entry) {
        self.files += 1;
        self.bytes += entry.on_disk;
    }
}

fn print(what: &str, sum: Sum) {
    println!(
        "  {what:<44} {:>9} files {:>16} bytes",
        sum.files, sum.bytes
    );
}

fn step(difference: u64) -> usize {
    let at = STEPS.iter().position(|step| difference < step.1);
    at.unwrap_or(STEPS.len() - 1)
}

/// `now` is a date in Windows' format.
pub fn dates(listing: &Listing, now: u64, folder: Option<&str>) {
    let mut name_later = [Sum::default(); STEPS.len()];
    let mut file_later = [Sum::default(); STEPS.len()];
    let (mut future, mut zero, mut several) = (Sum::default(), Sum::default(), Sum::default());
    let (mut names_differ, mut links_as_created, mut rules_differ) = Default::default();
    let mut recent = [[Sum::default(); 4]; 3];
    for entry in listing.entries.iter().filter(|entry| !entry.is_directory) {
        let names = || entry.names.iter().map(|name| name.created);
        let earliest = names().min().unwrap_or(0);
        let latest = names().max().unwrap_or(0);
        if earliest >= entry.created {
            name_later[step(earliest - entry.created)].add(entry);
        } else {
            file_later[step(entry.created - earliest)].add(entry);
        }
        let by_earliest = entry.created.max(earliest);
        let by_latest = entry.created.max(latest);
        if by_latest > now {
            future.add(entry);
        }
        if earliest == 0 || entry.created == 0 {
            zero.add(entry);
        }
        if entry.names.len() > 1 {
            several.add(entry);
            if latest - earliest > 2 * SECOND {
                Sum::add(&mut names_differ, entry);
            }
            if names().any(|date| date == entry.created) {
                Sum::add(&mut links_as_created, entry);
            }
            if by_latest - by_earliest > 2 * SECOND {
                Sum::add(&mut rules_differ, entry);
            }
        }
        for (days, sums) in [1, 7, 30].into_iter().zip(&mut recent) {
            let start = now - days * DAY;
            let dates = [entry.created, earliest, by_earliest, by_latest];
            for (date, sum) in dates.into_iter().zip(sums) {
                if date >= start {
                    sum.add(entry);
                }
            }
        }
    }
    println!("the name's date is the same or later, by");
    for (step, sum) in STEPS.iter().zip(name_later) {
        print(step.0, sum);
    }
    println!("the file's own date is later, by");
    for (step, sum) in STEPS.iter().zip(file_later) {
        print(step.0, sum);
    }
    println!("of all files");
    print("later than now", future);
    print("a date is zero", zero);
    print("several names", several);
    print("  whose dates differ", names_differ);
    print("  one has the file's own date", links_as_created);
    print(
        "  earliest and latest name give other answers",
        rules_differ,
    );
    for (days, sums) in [1, 7, 30].into_iter().zip(recent) {
        println!("arrived in the last {days} days, by");
        let rules = [
            "the file's own date",
            "the earliest name's date",
            "the later of those two",
            "the latest of all dates",
        ];
        for (rule, sum) in rules.into_iter().zip(sums) {
            print(rule, sum);
        }
    }

    let Some(folder) = folder else { return };
    let start = format!("{}\\", folder.to_lowercase());
    println!("in that folder: file's own date, its names' dates, modified (UTC)");
    let mut lines = Vec::new();
    for entry in listing.entries.iter().filter(|entry| !entry.is_directory) {
        for path in listing.paths(entry) {
            if path.to_lowercase().starts_with(&start) {
                let names: Vec<_> = entry.names.iter().map(|n| text(n.created)).collect();
                let (created, modified) = (text(entry.created), text(entry.modified));
                let names = names.join(", ");
                let path = &path[start.len()..];
                lines.push(format!("  {path:<36} {created} | {names} | {modified}"));
            }
        }
    }
    lines.sort();
    lines.iter().for_each(|line| println!("{line}"));
}

/// Year, day of the year and time, which is enough to compare.
fn text(date: u64) -> String {
    let seconds = date / SECOND;
    let (mut day, second) = (seconds / 86_400, seconds % 86_400);
    let mut year = 1601;
    loop {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let length = if leap { 366 } else { 365 };
        if day < length {
            break;
        }
        day -= length;
        year += 1;
    }
    let (hour, minute) = (second / 3600, second / 60 % 60);
    format!(
        "{year}/{} {hour:02}:{minute:02}:{:02}",
        day + 1,
        second % 60
    )
}
