//! The two answers, for made-up lists of files.

use whatfilled_arrivals::*;
use whatfilled_ntfs::{AlternateStream, Entry, Error, FileReference, Listing, Name};

const MB: u64 = 1024 * 1024;
/// The period in most tests.
const PERIOD: Period = Period {
    from: 1000,
    until: 2000,
    now: 2000,
};

/// A list with only the top folder, to which each test adds what it needs.
struct Drive(Listing);

impl Drive {
    fn new() -> Drive {
        let mut drive = Drive(Listing {
            entries: Vec::new(),
            unreadable: Vec::new(),
        });
        drive.add(5, true, ".", None, 0, 0);
        drive
    }

    fn add(
        &mut self,
        record: u64,
        is_directory: bool,
        name: &str,
        parent: Option<usize>,
        date: u64,
        on_disk: u64,
    ) -> usize {
        self.0.entries.push(Entry {
            reference: FileReference {
                record,
                sequence: 1,
            },
            is_directory,
            created: date,
            modified: date,
            names: [Name {
                text: name.into(),
                created: date,
                parent,
            }]
            .into(),
            size: on_disk,
            on_disk,
            alternate_streams: Box::default(),
        });
        self.0.entries.len() - 1
    }

    fn folder(&mut self, name: &str, parent: usize) -> usize {
        let record = 100 + self.0.entries.len() as u64;
        self.add(record, true, name, Some(parent), 0, 0)
    }

    fn file(&mut self, name: &str, parent: usize, date: u64, on_disk: u64) -> usize {
        let record = 100 + self.0.entries.len() as u64;
        self.add(record, false, name, Some(parent), date, on_disk)
    }

    fn arrived(&self) -> Arrived {
        let result = arrived(&self.0, PERIOD);
        // These are always true.
        let places = result.places.iter();
        let bytes = places.fold(0, |sum: u64, place| sum.saturating_add(place.sum.bytes));
        assert_eq!(bytes, result.total.bytes);
        let files: u64 = result.places.iter().map(|place| place.sum.files).sum();
        assert_eq!(files, result.total.files);
        assert_eq!(files, result.files.len() as u64);
        result
    }

    /// Each place and its size.
    fn places(&self) -> Vec<(Where, u64)> {
        let places = self.arrived().places.into_iter();
        places
            .map(|place| (place.location, place.sum.bytes))
            .collect()
    }
}

fn inside(path: &str) -> Where {
    Where::In(path.into())
}

fn elsewhere(path: &str) -> Where {
    Where::ElsewhereIn(path.into())
}

#[test]
fn the_edges_of_the_period_belong_to_it() {
    for (date, is_in) in [
        (0, false),
        (999, false),
        (1000, true),
        (1500, true),
        (2000, true),
        (2001, false),
        (u64::MAX, false),
    ] {
        let mut drive = Drive::new();
        drive.file("a", 0, date, 10);
        let result = drive.arrived();
        assert_eq!(result.files.len(), usize::from(is_in), "{date}");
        let future = Sum {
            files: u64::from(date > 2000),
            bytes: if date > 2000 { 10 } else { 0 },
        };
        assert_eq!(result.in_future, future, "{date}");
    }
}

#[test]
fn the_latest_of_all_created_dates_counts() {
    // (the file's own, its names', when it arrived). Measured: see the Stage 4 Report.
    let cases = [
        ("an ordinary file", 1500, vec![1500], 1500),
        (
            "unzipped, with the date from the archive",
            7,
            vec![1500],
            1500,
        ),
        ("a program gave it a later date", 1500, vec![7], 1500),
        ("with a second name", 500, vec![500, 500], 500),
        ("unzipped, then a second name", 7, vec![1500, 7], 1500),
        ("the same, names in another order", 7, vec![7, 1500], 1500),
        ("without any name", 1500, vec![], 1500),
    ];
    for (case, own, names, expected) in cases {
        let mut drive = Drive::new();
        let file = drive.file("a", 0, own, 10);
        let names = names.into_iter().map(|created| Name {
            text: "a".into(),
            created,
            parent: Some(0),
        });
        drive.0.entries[file].names = names.collect();
        assert_eq!(arrived_on(&drive.0.entries[file]), expected, "{case}");
    }
}

#[test]
fn a_file_with_several_names_counts_once() {
    let mut drive = Drive::new();
    let one = drive.folder("one", 0);
    let two = drive.folder("two", 0);
    let file = drive.file("first", one, 1500, 10);
    drive.0.entries[file].names = [("first", one), ("second", two)]
        .map(|(text, parent)| Name {
            text: text.into(),
            created: 1500,
            parent: Some(parent),
        })
        .into();
    assert_eq!(
        drive.arrived().total,
        Sum {
            files: 1,
            bytes: 10
        }
    );
    // It is shown under its first name only.
    assert_eq!(drive.places(), [(inside(r"one\first"), 10)]);
}

#[test]
fn nothing_arrived() {
    let empty = Listing {
        entries: Vec::new(),
        unreadable: vec![(70, Error::BadRecord("damaged"))],
    };
    let result = arrived(&empty, PERIOD);
    assert_eq!(result.total, Sum::default());
    assert!(result.files.is_empty() && result.places.is_empty());
    assert_eq!(result.unreadable, 1);
    assert!(may_have_grown(&empty, PERIOD).files.is_empty());

    let mut drive = Drive::new();
    drive.file("old", 0, 10, 10);
    drive.add(200, true, "new folder", Some(0), 1500, 10);
    assert_eq!(drive.arrived().total, Sum::default());
}

#[test]
fn empty_files_arrive_too() {
    let mut drive = Drive::new();
    let folder = drive.folder("folder", 0);
    drive.file("a", folder, 1500, 0);
    drive.file("b", folder, 1500, 0);
    let result = drive.arrived();
    assert_eq!(result.total, Sum { files: 2, bytes: 0 });
    assert_eq!(drive.places(), [(inside("folder"), 0)]);
}

#[test]
fn sizes_near_the_maximum() {
    let mut drive = Drive::new();
    let folder = drive.folder("folder", 0);
    for name in ["a", "b", "c"] {
        drive.file(name, folder, 1500, u64::MAX);
    }
    assert_eq!(drive.arrived().total.bytes, u64::MAX);
    for file in &mut drive.0.entries[2..] {
        (file.created, file.names[0].created) = (1, 1);
    }
    assert_eq!(may_have_grown(&drive.0, PERIOD).files, [2, 3, 4]);
}

#[test]
fn goes_down_while_one_thing_holds_most() {
    let mut drive = Drive::new();
    let users = drive.folder("Users", 0);
    let me = drive.folder("me", users);
    let downloads = drive.folder("Downloads", me);
    let game = drive.folder("game", downloads);
    for part in ["1", "2", "3"] {
        drive.file(part, game, 1500, 30); // No single one holds most of the game.
    }
    drive.file("small", downloads, 1500, 5);
    drive.file("old", downloads, 5, 1000);
    drive.file("tiny", me, 1500, 1);
    drive.file("note", 0, 1500, 2);
    let expected = [
        (inside(r"Users\me\Downloads\game"), 90),
        (elsewhere(r"Users\me\Downloads"), 5),
        (inside("note"), 2),
        (elsewhere(r"Users\me"), 1),
    ];
    assert_eq!(drive.places(), expected);

    // One file that holds most of its folder is the answer itself.
    drive.file("film", downloads, 1500, 2000);
    let expected = [
        (inside(r"Users\me\Downloads\film"), 2000),
        (elsewhere(r"Users\me\Downloads"), 95),
        (inside("note"), 2),
        (elsewhere(r"Users\me"), 1),
    ];
    assert_eq!(drive.places(), expected);
}

#[test]
fn several_large_folders_next_to_each_other() {
    let mut drive = Drive::new();
    let games = drive.folder("games", 0);
    for (name, bytes) in [("a", 30), ("b", 28), ("c", 26), ("d", 9), ("e", 7)] {
        let game = drive.folder(name, games);
        // Two equal halves, so that it never goes down further.
        drive.file("1", game, 1500, bytes);
        drive.file("2", game, 1500, bytes);
    }
    let expected = [
        (inside(r"games\a"), 60),
        (inside(r"games\b"), 56),
        (inside(r"games\c"), 52),
        (elsewhere("games"), 32), // d and e hold less than a tenth.
    ];
    assert_eq!(drive.places(), expected);
}

#[test]
fn does_not_go_down_in_something_small() {
    let mut drive = Drive::new();
    let a = drive.folder("a", 0);
    for name in ["1", "2", "3"] {
        drive.file(name, a, 1500, 30);
    }
    // 4 of the 94 bytes in `a`, all in one file. Not worth a place.
    let small = drive.folder("small", a);
    drive.file("only", small, 1500, 4);
    assert_eq!(drive.places(), [(inside("a"), 94)]);
}

#[test]
fn what_ntfs_keeps_and_what_has_no_folder() {
    let mut drive = Drive::new();
    drive.add(0, false, "$MFT", Some(0), 1500, 50);
    let extend = drive.add(11, true, "$Extend", Some(0), 1, 0);
    drive.file("$UsnJrnl", extend, 1500, 20);
    let lost = drive.add(300, true, "lost", None, 1, 0);
    drive.file("in a lost folder", lost, 1500, 7);
    drive.add(301, false, "lost file", None, 1500, 6);
    drive.file("normal", 0, 1500, 3);
    let expected = [
        (Where::NtfsOwn, 70),
        (Where::Unknown, 13),
        (inside("normal"), 3),
    ];
    assert_eq!(drive.places(), expected);
}

#[test]
fn when_most_of_it_arrived() {
    let mut drive = Drive::new();
    let folder = drive.folder("folder", 0);
    let mostly = |drive: &Drive| drive.arrived().places[0].mostly;
    drive.file("a", folder, 1700, 40);
    assert_eq!(drive.arrived().places[0].mostly, (1700, 1700));
    drive.file("b", folder, 1800, 40);
    drive.file("early and small", folder, 1001, 1);
    drive.file("late and small", folder, 1999, 1);
    assert_eq!(mostly(&drive), (1700, 1800));
    // Without any bytes, it is the date of the first file.
    for file in &mut drive.0.entries {
        file.on_disk = 0;
    }
    assert_eq!(mostly(&drive), (1001, 1001));
}

#[test]
fn files_are_listed_largest_first() {
    let mut drive = Drive::new();
    let small = drive.file("small", 0, 1500, 1);
    let large = drive.file("large", 0, 1500, 9);
    let other = drive.file("other", 0, 1500, 1);
    assert_eq!(drive.arrived().files, [large, small, other]);
}

#[test]
fn what_may_have_grown() {
    // (case, arrived, modified, size, is it in the list)
    let cases = [
        ("large, old and changed", 999, 1500, LARGE, true),
        ("just too small", 999, 1500, LARGE - 1, false),
        ("changed at the start", 1, 1000, LARGE, true),
        ("changed just before", 1, 999, LARGE, false),
        ("changed at the end", 1, 2000, LARGE, true),
        ("arrived at the start", 1000, 1500, LARGE, false),
        ("arrived in the future", 3000, 1500, LARGE, false),
    ];
    for (case, date, modified, size, is_in) in cases {
        let mut drive = Drive::new();
        let file = drive.file("a", 0, date, size);
        drive.0.entries[file].modified = modified;
        let result = may_have_grown(&drive.0, PERIOD);
        assert_eq!(result.files.len(), usize::from(is_in), "{case}");
        assert_eq!(result.in_future, 0, "{case}");
        // Never in both answers.
        if is_in {
            assert_eq!(drive.arrived().total.files, 0, "{case}");
        }
    }
    assert_eq!(LARGE, 100 * MB);

    let mut drive = Drive::new();
    let one = drive.file("one", 0, 1, LARGE);
    let two = drive.file("two", 0, 1, 2 * LARGE);
    let later = drive.file("later than now", 0, 1, LARGE);
    for (at, modified) in [(one, 1500), (two, 1500), (later, 2001)] {
        drive.0.entries[at].modified = modified;
    }
    let result = may_have_grown(&drive.0, PERIOD);
    assert_eq!(result.files, [two, one]);
    assert_eq!(result.in_future, 1);
    // Large folders do not exist, but a damaged drive can say so.
    drive.0.entries[two].is_directory = true;
    assert_eq!(may_have_grown(&drive.0, PERIOD).files, [one]);
}

#[test]
fn a_period_in_the_past_has_an_end() {
    let past = Period {
        from: 1000,
        until: 1200,
        now: 2000,
    };
    let mut drive = Drive::new();
    let first = drive.file("at its start", 0, 1000, 1);
    let last = drive.file("at its end", 0, 1200, 2);
    drive.file("after it", 0, 1201, 4);
    drive.file("in the future", 0, 2001, 8);
    let result = arrived(&drive.0, past);
    assert_eq!(result.files, [last, first]);
    assert_eq!(result.total, Sum { files: 2, bytes: 3 });
    assert_eq!(result.in_future, Sum { files: 1, bytes: 8 });

    let mut drive = Drive::new();
    let changed = drive.file("changed in it", 0, 1, LARGE);
    let again = drive.file("maybe in it, but surely later", 0, 1, LARGE);
    let wrong = drive.file("in the future", 0, 1, LARGE);
    for (at, modified) in [(changed, 1200), (again, 1201), (wrong, 2001)] {
        drive.0.entries[at].modified = modified;
    }
    let result = may_have_grown(&drive.0, past);
    assert_eq!(result.files, [changed]);
    assert_eq!(result.in_future, 1);

    // An end after now changes nothing.
    let long = Period {
        until: u64::MAX,
        ..PERIOD
    };
    let mut drive = Drive::new();
    drive.file("later than now", 0, 2001, 1);
    assert_eq!(arrived(&drive.0, long).total, Sum::default());
}

#[test]
fn sorted_by_date_gives_the_same_answers() {
    // Few dates and sizes, so that many are equal.
    let mut drive = Drive::new();
    let mut number = 1_u64;
    let mut random = |below: u64| {
        number = number
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (number >> 33) % below
    };
    let mut folders = vec![0];
    for at in 0..2000 {
        let parent = folders[random(folders.len() as u64) as usize];
        if at % 20 == 0 {
            folders.push(drive.folder(&format!("folder {at}"), parent));
            continue;
        }
        let size = if random(5) == 0 {
            LARGE
        } else {
            random(4) * MB
        };
        let file = drive.file(&format!("file {at}"), parent, random(30), size);
        drive.0.entries[file].modified = random(30);
    }
    drive.0.unreadable.push((70, Error::BadRecord("damaged")));
    let sorted = ByDate::new(&drive.0);
    for from in 0..30 {
        for until in [0, 5, from, 25, 29, u64::MAX] {
            for now in [0, 20, 25, u64::MAX] {
                let period = Period { from, until, now };
                let (one, other) = (arrived(&drive.0, period), sorted.arrived(&drive.0, period));
                assert_eq!(format!("{one:?}"), format!("{other:?}"), "{period:?}");
                assert_eq!(sorted.total(period), one.total, "{period:?}");
                let one = may_have_grown(&drive.0, period);
                let other = sorted.may_have_grown(&drive.0, period);
                assert_eq!(format!("{one:?}"), format!("{other:?}"), "{period:?}");
            }
        }
    }
}

#[test]
fn the_categories_add_up_to_the_total() {
    let names = [
        "a.mp4", "b.MKV", "c.jpg", "d.mp3", "e.pdf", "f.zip", "g.exe", "h.vhdx", "i", ".mp4", "j.",
    ];
    let mut drive = Drive::new();
    for at in 0..1100_u64 {
        let name = names[at as usize % names.len()];
        drive.file(name, 0, at % 30, at);
    }
    // Neither a folder nor a name that is not the first one counts as a video.
    drive.folder("folder.mp4", 0);
    let several = drive.file("first.pdf", 0, 3, 5);
    let second = Name {
        text: "second.mp4".into(),
        created: 3,
        parent: Some(0),
    };
    let first = drive.0.entries[several].names[0].clone();
    drive.0.entries[several].names = [first, second].into();
    let nameless = drive.file("a", 0, 4, u64::MAX);
    drive.0.entries[nameless].names = [].into();

    let sorted = ByDate::new(&drive.0);
    assert_eq!(Category::of(&drive.0.entries[several]), Category::Documents);
    assert_eq!(Category::of(&drive.0.entries[nameless]), Category::Other);
    for from in 0..31 {
        for until in [0, 3, from, 25, u64::MAX] {
            let now = 28;
            let period = Period { from, until, now };
            // Counted plainly, file by file.
            let mut expected = Category::ALL.map(|category| (category, Sum::default()));
            for at in arrived(&drive.0, period).files {
                let file = &drive.0.entries[at];
                let name = file.names.first().map_or("", |name| &*name.text);
                let category = Category::of_name(name);
                let sum = expected.iter_mut().find(|(one, _)| *one == category);
                sum.unwrap().1.add(file.on_disk);
            }
            let result = sorted.by_category(period);
            assert_eq!(result, expected, "{period:?}");

            let total = sorted.total(period);
            let files: u64 = result.iter().map(|(_, sum)| sum.files).sum();
            let bytes = result.iter().map(|(_, sum)| sum.bytes);
            assert_eq!(files, total.files, "{period:?}");
            assert_eq!(bytes.fold(0, u64::saturating_add), total.bytes);
        }
    }
}

#[test]
fn well_known_places_have_a_label() {
    let mut drive = Drive::new();
    let windows = drive.folder("Windows", 0);
    let store = drive.folder("WinSxS", windows);
    drive.file("a", store, 1500, 60);
    drive.file("b", store, 1500, 30);
    drive.file("c", store, 1500, 10);
    drive.file("hiberfil.sys", 0, 1500, 50);
    drive.file("other", 0, 1500, 5);
    drive.file("in windows", windows, 1500, 1);
    drive.add(1, false, "$MFT", Some(0), 1500, 3);
    drive.add(300, false, "lost", None, 1500, 2);

    let result = drive.arrived();
    let labels = result.places.iter().map(|place| {
        let label = place.at.and_then(|at| label_of(&drive.0, at));
        (place.location.clone(), label)
    });
    let parts_of_windows = Some("Parts of Windows and its updates");
    assert_eq!(
        labels.collect::<Vec<_>>(),
        [
            (inside(r"Windows\WinSxS\a"), parts_of_windows),
            (inside("hiberfil.sys"), Some("Windows hibernation file")),
            (elsewhere(r"Windows\WinSxS"), parts_of_windows),
            (inside("other"), None),
            (Where::NtfsOwn, None),
            (Where::Unknown, None),
            // Holds a known place, but is none.
            (elsewhere("Windows"), None),
        ]
    );
}

#[test]
fn the_first_name_with_a_label_counts() {
    let mut drive = Drive::new();
    let windows = drive.folder("Windows", 0);
    let [system, store, temp] =
        ["System32", "WinSxS", "Temp"].map(|name| drive.folder(name, windows));
    let file = drive.file("a.dll", system, 1500, 10);
    assert_eq!(label_of(&drive.0, file), None);
    drive.0.entries[file].names = [system, store, temp]
        .map(|parent| Name {
            text: "a.dll".into(),
            created: 1500,
            parent: Some(parent),
        })
        .into();
    assert_eq!(
        label_of(&drive.0, file),
        Some("Parts of Windows and its updates")
    );
    assert_eq!(label_of(&drive.0, 0), None);
    assert_eq!(label_of(&drive.0, usize::MAX), None);
}

const DAY: u64 = 24 * 3600 * 10_000_000;

/// The step of a file that arrived and was changed this many units of time before `now`.
fn age(arrived: i64, modified: i64) -> Age {
    let now = 5000 * DAY;
    let mut drive = Drive::new();
    let at = drive.file("file", 0, now.saturating_add_signed(-arrived), 1);
    drive.0.entries[at].modified = now.saturating_add_signed(-modified);
    Age::of(&drive.0.entries[at], now)
}

#[test]
fn both_sides_of_each_limit() {
    let limits = [
        (30, Age::Month, Age::HalfYear),
        (183, Age::HalfYear, Age::Year),
        (365, Age::Year, Age::TwoYears),
        (730, Age::TwoYears, Age::Older),
    ];
    for (days, younger, older) in limits {
        let limit = days * DAY as i64;
        // Whichever of the two dates is the later one.
        for other in [0, 1, 1000 * DAY as i64] {
            assert_eq!(age(limit, limit + other), younger, "{days} days");
            assert_eq!(age(limit + other, limit), younger, "{days} days");
            assert_eq!(age(limit + 1, limit + 1 + other), older, "{days} days");
            assert_eq!(age(limit + 1 + other, limit + 1), older, "{days} days");
        }
    }
    assert_eq!(age(0, 0), Age::Month);
    // From the newest to the oldest, and each is at its own place.
    for (at, age) in Age::ALL.into_iter().enumerate() {
        assert_eq!(age as usize, at);
    }
}

#[test]
fn a_file_is_as_old_as_the_later_of_its_dates() {
    let days = |days: i64| days * DAY as i64;
    // Installed yesterday, with the dates of its maker.
    assert_eq!(age(days(1), days(1100)), Age::Month);
    // There for long, and changed yesterday.
    assert_eq!(age(days(1100), days(1)), Age::Month);
    // Unzipped yesterday: only the date of its name says so.
    let now = 5000 * DAY;
    let mut drive = Drive::new();
    let at = drive.file("photo", 0, now - 3000 * DAY, 1);
    assert_eq!(Age::of(&drive.0.entries[at], now), Age::Older);
    drive.0.entries[at].names[0].created = now - DAY;
    assert_eq!(Age::of(&drive.0.entries[at], now), Age::Month);
}

#[test]
fn a_date_that_can_not_be_right_has_no_age() {
    let days = |days: i64| days * DAY as i64;
    // In the future, whichever it is, and however little.
    assert_eq!(age(-1, days(9)), Age::Unknown);
    assert_eq!(age(days(9), -1), Age::Unknown);
    // Missing: NTFS then has a zero.
    let missing = days(5000);
    assert_eq!(age(missing, days(9)), Age::Unknown);
    assert_eq!(age(days(9), missing), Age::Unknown);
    assert_eq!(age(missing, missing), Age::Unknown);
}

/// Gives an entry an extra stream with this name, whose own bytes are in `on_disk` of the file already.
fn add_stream(drive: &mut Drive, at: usize, name: &str) {
    let stream = AlternateStream {
        name: name.into(),
        size: 26,
        on_disk: 0,
    };
    let entry = &mut drive.0.entries[at];
    entry.alternate_streams = [&*entry.alternate_streams, &[stream]].concat().into();
}

#[test]
fn only_the_mark_says_that_a_file_was_downloaded() {
    let mut drive = Drive::new();
    let folder = drive.folder("Downloads", 0);
    drive.file("no stream", folder, 1500, 64);
    for (at, (name, size)) in [
        ("Zone.Identifier", 1),
        ("zone.identifier", 2),
        ("ZONE.IDENTIFIER", 4),
        ("Zone.Identifier ", 8),
        ("Zone.Identifier2", 16),
        ("", 32),
    ]
    .into_iter()
    .enumerate()
    {
        // Some have another stream first. The date means nothing here, also if it can't be right.
        let file = drive.file(name, folder, [0, 1500, 9000][at % 3], size);
        if at % 2 == 1 {
            add_stream(&mut drive, file, "SmartScreen");
        }
        add_stream(&mut drive, file, name);
        assert_eq!(is_marked(&drive.0.entries[file]), size < 8, "{name:?}");
    }
    // A folder can have streams too, but only files are counted.
    add_stream(&mut drive, folder, "Zone.Identifier");
    let found = downloaded(&drive.0);
    assert_eq!(found.total, Sum { files: 3, bytes: 7 });
    let sizes = found.files.iter().map(|&at| drive.0.entries[at].on_disk);
    assert_eq!(sizes.collect::<Vec<_>>(), [4, 2, 1]);
    assert_eq!(downloaded(&Drive::new().0).total, Sum::default());
}

#[test]
fn a_marked_file_with_two_names_counts_once() {
    let mut drive = Drive::new();
    let file = drive.file("a.zip", 0, 1500, 100);
    let mut names = drive.0.entries[file].names.to_vec();
    names.push(names[0].clone());
    drive.0.entries[file].names = names.into();
    add_stream(&mut drive, file, "Zone.Identifier");
    let found = downloaded(&drive.0);
    assert_eq!((found.total.files, found.total.bytes), (1, 100));
}
