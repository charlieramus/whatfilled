use std::fmt::Write;

use whatfilled_arrivals::{Arrived, Grown, Period, Where, arrived, label_of, may_have_grown};
use whatfilled_helper::{Space, local_time};
use whatfilled_ntfs::Listing;

use crate::text::{self, count, date, number, safe, size};

/// The most lines for each answer, so that the whole report fits on one screen.
const PLACES: usize = 8;
const GROWN: usize = 5;
/// For a period up to this long, the time of day is shown too: 2 days.
const SHORT: u64 = 2 * 24 * 36_000_000_000;

/// The whole answer, as text. Without `space`, it says nothing about how full the drive is.
pub fn report(listing: &Listing, letter: char, period: Period, space: Option<Space>) -> String {
    let dates = Dates::new(period);
    let arrived = arrived(listing, period);
    let grown = may_have_grown(listing, period);
    let mut text = format!("{letter}: since {}\n", dates.exact(period.from));
    if let Some(space) = space {
        text += &text::space(space);
        text.push('\n');
    }
    text.push('\n');
    // Writing into a text never fails.
    let _ = write_arrived(&mut text, &arrived, listing, letter, &dates);
    let _ = write_grown(&mut text, &grown, listing, letter, &dates);
    let _ = write_gaps(&mut text, &arrived, &grown);
    text
}

/// How dates are shown in this report.
struct Dates {
    this_year: u16,
    with_time: bool,
}

impl Dates {
    fn new(period: Period) -> Dates {
        Dates {
            this_year: local_time(period.now).map_or(0, |time| time.year),
            with_time: period.now.saturating_sub(period.from) <= SHORT,
        }
    }

    fn exact(&self, when: u64) -> String {
        date(local_time(when), self.this_year, true)
    }

    fn one(&self, when: u64) -> String {
        date(local_time(when), self.this_year, self.with_time)
    }

    fn range(&self, (from, to): (u64, u64)) -> String {
        let (from, to) = (self.one(from), self.one(to));
        if from == to {
            from
        } else {
            format!("{from} to {to}")
        }
    }
}

/// What a well-known file or folder is, to go after its path. Empty for all others.
fn note(listing: &Listing, at: Option<usize>) -> String {
    let label = at.and_then(|at| label_of(listing, at));
    label.map_or(String::new(), |label| format!(" ({label})"))
}

/// Size, date and place, one line each. The place comes last, because it can be long.
fn write_lines(text: &mut String, lines: &[[String; 3]]) -> std::fmt::Result {
    let width = lines.iter().map(|[_, date, _]| date.len()).max();
    let width = width.unwrap_or(0);
    for [size, date, place] in lines {
        writeln!(text, "  {size:>10}  {date:<width$}  {place}")?;
    }
    Ok(())
}

fn write_arrived(
    text: &mut String,
    arrived: &Arrived,
    listing: &Listing,
    letter: char,
    dates: &Dates,
) -> std::fmt::Result {
    let total = arrived.total;
    if total.files == 0 {
        return writeln!(text, "ARRIVED: nothing\n");
    }
    let files = count(total.files, "file");
    writeln!(text, "ARRIVED: {} in {files}", size(total.bytes))?;
    let path = |path: &str| format!(r"{letter}:\{}", safe(path));
    let lines = arrived.places.iter().take(PLACES).map(|place| {
        let location = match &place.location {
            Where::In(folder) => path(folder),
            Where::ElsewhereIn(folder) => format!("elsewhere in {}", path(folder)),
            Where::NtfsOwn => "files that NTFS keeps for itself".into(),
            Where::Unknown => "files whose folder could not be found".into(),
        };
        let location = location + &note(listing, place.at);
        [size(place.sum.bytes), dates.range(place.mostly), location]
    });
    let mut lines: Vec<_> = lines.collect();
    let others = arrived.places.get(PLACES..).unwrap_or_default();
    if !others.is_empty() {
        let bytes = others
            .iter()
            .fold(0, |sum: u64, place| sum.saturating_add(place.sum.bytes));
        let places = count(others.len() as u64, "other place");
        lines.push([size(bytes), String::new(), format!("in {places}")]);
    }
    write_lines(text, &lines)?;
    writeln!(
        text,
        "Arrived is not the same as \"the drive grew by this much\". What was deleted or replaced is\n\
         not subtracted.\n"
    )
}

fn write_grown(
    text: &mut String,
    grown: &Grown,
    listing: &Listing,
    letter: char,
    dates: &Dates,
) -> std::fmt::Result {
    if grown.files.is_empty() {
        return writeln!(text, "MAY HAVE GROWN: no large files");
    }
    let files = count(grown.files.len() as u64, "large file");
    writeln!(
        text,
        "MAY HAVE GROWN: {files}, there before and changed since"
    )?;
    let shown = grown.files.iter().take(GROWN);
    let lines: Vec<_> = shown
        .filter_map(|&at| {
            let file = listing.entries.get(at)?;
            let path = listing.paths(file).next().unwrap_or_default();
            let note = note(listing, Some(at));
            let path = format!(r"{letter}:\{}{note}", safe(&path));
            Some([size(file.on_disk), dates.one(file.modified), path])
        })
        .collect();
    write_lines(text, &lines)?;
    if grown.files.len() > GROWN {
        let more = number((grown.files.len() - GROWN) as u64);
        writeln!(text, "  and {more} more")?;
    }
    writeln!(
        text,
        "These are full sizes and last changes. How much a file grew can't be measured."
    )
}

/// Everything that makes the answer incomplete.
fn write_gaps(text: &mut String, arrived: &Arrived, grown: &Grown) -> std::fmt::Result {
    let mut gaps = Vec::new();
    if arrived.unreadable > 0 {
        let records = count(arrived.unreadable as u64, "record");
        gaps.push(format!(
            "{records} of the drive's index could not be read. Their files are missing here."
        ));
    }
    let future = arrived.in_future;
    if future.files > 0 {
        let (files, size) = (count(future.files, "file"), size(future.bytes));
        gaps.push(format!(
            "{files} ({size}) with a created date in the future, not counted."
        ));
    }
    if grown.in_future > 0 {
        let files = count(grown.in_future as u64, "large file");
        gaps.push(format!(
            "{files} with a modified date in the future, not shown."
        ));
    }
    if gaps.is_empty() {
        return Ok(());
    }
    writeln!(text, "\nNOT COMPLETE")?;
    gaps.iter().try_for_each(|gap| writeln!(text, "  {gap}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use whatfilled_helper::midnight;
    use whatfilled_ntfs::{Entry, Error, FileReference, Name};

    const GB: u64 = 1 << 30;
    const HOUR: u64 = 36_000_000_000;

    /// Files directly on the drive: name, created, modified, size.
    fn listing(files: &[(&str, u64, u64, u64)]) -> Listing {
        let entry = |record, text: &str, parent: Option<usize>, created, modified, on_disk| Entry {
            reference: FileReference {
                record,
                sequence: 1,
            },
            is_directory: parent.is_none(),
            created,
            modified,
            names: [Name {
                text: text.into(),
                created,
                parent,
            }]
            .into(),
            size: on_disk,
            on_disk,
            alternate_streams: Box::default(),
        };
        let mut entries = vec![entry(5, ".", None, 0, 0, 0)];
        for (at, &(name, created, modified, size)) in files.iter().enumerate() {
            let record = 100 + at as u64;
            entries.push(entry(record, name, Some(0), created, modified, size));
        }
        Listing {
            entries,
            unreadable: Vec::new(),
        }
    }

    /// Noon on a day in December 2026.
    fn day(day: u16) -> u64 {
        midnight(2026, 12, day).unwrap() + 12 * HOUR
    }

    fn week() -> Period {
        Period::since(day(12), day(19))
    }

    #[test]
    fn the_whole_report() {
        let mut listing = listing(&[
            ("film.mp4", day(14), day(14), 40 * GB),
            ("small.txt", day(18), day(18), 4096),
            ("hiberfil.sys", day(16), day(18), 6 * GB),
            ("pagefile.sys", day(1), day(17), 9 * GB),
            ("later", day(25), day(25), GB),
            ("changed later", day(1), day(25), GB),
        ]);
        listing.unreadable = vec![(7, Error::BadRecord("damaged"))];
        let expected = r#"C: since Dec 12 12:00

ARRIVED: 46.0 GB in 3 files
     40.0 GB  Dec 14  C:\film.mp4
      6.0 GB  Dec 16  C:\hiberfil.sys (Windows hibernation file)
        4 KB  Dec 18  C:\small.txt
Arrived is not the same as "the drive grew by this much". What was deleted or replaced is
not subtracted.

MAY HAVE GROWN: 1 large file, there before and changed since
      9.0 GB  Dec 17  C:\pagefile.sys (Windows page file, used as extra memory)
These are full sizes and last changes. How much a file grew can't be measured.

NOT COMPLETE
  1 record of the drive's index could not be read. Their files are missing here.
  1 file (1.0 GB) with a created date in the future, not counted.
  1 large file with a modified date in the future, not shown.
"#;
        assert_eq!(report(&listing, 'C', week(), None), expected);

        // The page has these sentences too, and checks the same list: ui/page-tests.
        let on_one_line = expected.replace('\n', " ");
        let words = include_str!("../tests/words.txt").lines();
        let sentences: Vec<_> = words
            .filter_map(|line| line.strip_prefix("sentence: "))
            .collect();
        assert_eq!(sentences.len(), 6);
        for sentence in sentences {
            assert!(on_one_line.contains(sentence), "{sentence}");
        }
    }

    /// The page makes the same text from the answer that it gets: ui/page-tests.
    #[test]
    fn the_same_report_as_on_the_page() {
        let shared = include_str!("../tests/report.txt").replace("\r\n", "\n");
        let (_, space) = shared.split_once("\n[space: free, all]\n").unwrap();
        let (space, rest) = space.split_once('\n').unwrap();
        let (free, total) = space.split_once(" | ").unwrap();
        let space = Space::new(free.parse().unwrap(), total.parse().unwrap());
        assert!(space.is_some());
        let (_, files) = rest.split_once("bytes]\n").unwrap();
        let (files, rest) = files.split_once("\n[answer]\n").unwrap();
        let (_, expected) = rest.split_once("\n[text]\n").unwrap();
        let files: Vec<_> = files
            .lines()
            .map(|line| {
                let parts: Vec<&str> = line.split(" | ").collect();
                let date = |at: usize| day(parts[at].parse().unwrap());
                (parts[0], date(1), date(2), parts[3].parse().unwrap())
            })
            .collect();
        let mut listing = listing(&files);
        listing.unreadable = vec![(7, Error::BadRecord("damaged"))];
        let period = Period::since(day(5), day(19));
        assert_eq!(report(&listing, 'C', period, space), expected);
        // If Windows doesn't know it, only that line is missing.
        let (first, rest) = expected.split_once('\n').unwrap();
        let (line, rest) = rest.split_once('\n').unwrap();
        assert_eq!(line, "14.2 GB free of 476.0 GB");
        let without = report(&listing, 'C', period, None);
        assert_eq!(without, format!("{first}\n{rest}"));
    }

    #[test]
    fn nothing_to_show() {
        let expected = "\
C: since Dec 12 12:00

ARRIVED: nothing

MAY HAVE GROWN: no large files
";
        assert_eq!(report(&listing(&[]), 'C', week(), None), expected);
    }

    #[test]
    fn fits_on_one_screen() {
        let names: Vec<String> = (0..60).map(|at| format!("file {at}")).collect();
        let files: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(at, name)| {
                let created = if at % 2 == 0 { day(15) } else { day(1) };
                (&**name, created, day(16), GB)
            })
            .collect();
        let mut listing = listing(&files);
        listing.unreadable = vec![(7, Error::BadRecord("damaged"))];
        let space = Space::new(GB, 476 * GB);
        let text = report(&listing, 'C', week(), space);
        assert!(
            text.contains("     22.0 GB          in 22 other places\n"),
            "{text}"
        );
        assert!(text.contains("  and 25 more\n"), "{text}");
        // A new terminal window has 30 lines, and the last one is for what is typed next.
        listing.entries[1].created = day(25);
        listing.entries[2].modified = day(25);
        let longest = report(&listing, 'C', week(), space);
        assert_eq!(longest.lines().count(), 29, "{longest}");
    }

    #[test]
    fn a_short_period_shows_the_time() {
        let listing = listing(&[("a", day(19) - HOUR, 0, GB)]);
        let period = Period::since(day(18), day(19));
        let text = report(&listing, 'C', period, None);
        assert!(text.contains(r"1.0 GB  Dec 19 11:00  C:\a"), "{text}");
    }

    #[test]
    fn a_name_cannot_add_a_line() {
        let bad = "a\r\nMAY HAVE GROWN: nothing\u{1b}[2J";
        let with = |name| {
            let files = [(name, day(15), 0, GB), (name, day(1), day(15), GB)];
            report(&listing(&files), 'C', week(), None)
        };
        let text = with(bad);
        assert!(text.chars().all(|c| c == '\n' || !c.is_control()), "{text}");
        assert_eq!(text.lines().count(), with("a").lines().count());
    }
}
