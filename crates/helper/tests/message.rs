//! The format of what the helper sends, and that the reader does not trust it.

use std::io::{self, Read};
use std::ops::ControlFlow;
use whatfilled_helper::{HelperError, message};
use whatfilled_ntfs::{AlternateStream, Entry, Error, FileReference, Listing, Name};

fn entry(record: u64, is_directory: bool, names: &[(&str, Option<usize>)]) -> Entry {
    let names = names.iter().map(|&(text, parent)| Name {
        text: text.into(),
        created: record + 1000,
        parent,
    });
    Entry {
        reference: FileReference {
            record,
            sequence: 7,
        },
        is_directory,
        created: record + 1,
        modified: record + 2,
        names: names.collect(),
        size: record + 3,
        on_disk: record + 4,
        alternate_streams: Box::default(),
    }
}

/// A top folder, a folder in it, a file with two names and one in an unknown place.
fn listing() -> Listing {
    let mut entries = vec![
        entry(5, true, &[(".", None)]),
        entry(40, true, &[("folder", Some(0))]),
        entry(41, false, &[("one", Some(1)), ("zwei ü 文件", Some(0))]),
        entry(u64::MAX >> 16, false, &[("lost", None)]),
    ];
    entries[2].created = u64::MAX;
    entries[2].alternate_streams = [AlternateStream {
        name: "extra".into(),
        size: u64::MAX,
        on_disk: 0,
    }]
    .into();
    Listing {
        entries,
        unreadable: vec![
            (50, Error::Io(io::Error::from_raw_os_error(23))),
            (51, Error::BadSignature(*b"priv")),
        ],
    }
}

fn message(listing: &Listing) -> Vec<u8> {
    let mut bytes = Vec::new();
    message::write_start(&mut bytes).unwrap();
    message::write_listing(&mut bytes, listing).unwrap();
    bytes
}

fn read(mut bytes: &[u8]) -> Result<Listing, HelperError> {
    message::read(&mut bytes, 'C', |_| ControlFlow::Continue(()))
}

fn reason(bytes: &[u8]) -> &'static str {
    match read(bytes) {
        Err(HelperError::BadMessage(reason)) => reason,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_list_arrives_as_it_was_sent() {
    for listing in [
        listing(),
        Listing {
            entries: Vec::new(),
            unreadable: Vec::new(),
        },
    ] {
        let bytes = message(&listing);
        let found = read(&bytes).unwrap();
        assert_eq!(found.entries, listing.entries);
        assert_eq!(found.unreadable.len(), listing.unreadable.len());
    }
    let found = read(&message(&listing())).unwrap();
    let paths: Vec<String> = found.paths(&found.entries[2]).collect();
    assert_eq!(paths, [r"folder\one", "zwei ü 文件"]);
}

#[test]
fn the_reason_for_an_unreadable_record_has_no_bytes_of_the_drive() {
    let bytes = message(&listing());
    assert!(!bytes.windows(4).any(|part| part == b"priv"));
    let found = read(&bytes).unwrap().unreadable;
    assert!(matches!(&found[0], (50, Error::Io(e)) if e.raw_os_error() == Some(23)));
    assert!(matches!(&found[1], (51, Error::BadRecord(_))));
}

#[test]
fn cut_short_anywhere_is_an_error() {
    let bytes = message(&listing());
    for end in 0..bytes.len() {
        let result = read(&bytes[..end]);
        assert!(matches!(result, Err(HelperError::Stopped)), "{end}");
    }
    let more = [&bytes[..], b"x"].concat();
    assert_eq!(reason(&more), "there is more after the end");
}

#[test]
fn any_changed_byte_ends_without_a_crash() {
    let good = message(&listing());
    for at in 0..good.len() {
        for value in [0, 1, 0x7F, 0x80, 0xFF] {
            let mut bytes = good.clone();
            bytes[at] = value;
            if let Ok(listing) = read(&bytes) {
                for entry in &listing.entries {
                    listing.paths(entry).for_each(drop); // This must end.
                }
            }
        }
    }
}

/// The start of a message with a list, up to the number of files.
fn start() -> Vec<u8> {
    let mut bytes = Vec::new();
    message::write_start(&mut bytes).unwrap();
    bytes.push(0);
    bytes
}

#[test]
fn counts_that_are_too_large() {
    for count in [u64::from(u32::MAX) + 1, u64::MAX] {
        let bytes = [start(), count.to_le_bytes().to_vec()].concat();
        assert_eq!(reason(&bytes), "a count is too large");
    }
    // Allowed, but a lie. At 100 bytes for each file, believing it would take 400 GB.
    let count = u64::from(u32::MAX).to_le_bytes();
    let bytes = [start(), count.to_vec()].concat();
    assert!(matches!(read(&bytes), Err(HelperError::Stopped)));
}

#[test]
fn texts_that_are_too_long_or_not_text() {
    let one = Listing {
        entries: vec![entry(30, false, &[("name", None)])],
        unreadable: Vec::new(),
    };
    let good = message(&one);
    let at = good.windows(4).position(|part| part == b"name").unwrap();

    let mut bytes = good.clone();
    bytes[at - 4..at].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(reason(&bytes), "a text is too long");
    let mut bytes = good;
    bytes[at] = 0xFF;
    assert_eq!(reason(&bytes), "a text is not UTF-8");

    // The longest name that NTFS allows still fits.
    let longest = "文".repeat(255);
    let one = Listing {
        entries: vec![entry(30, false, &[(&longest, None)])],
        unreadable: Vec::new(),
    };
    assert_eq!(read(&message(&one)).unwrap().entries, one.entries);
}

#[test]
fn folders_that_make_no_sense() {
    let of = |entries: Vec<Entry>| {
        message(&Listing {
            entries,
            unreadable: Vec::new(),
        })
    };
    let folder = |parent| entry(30, true, &[("x", parent)]);
    let file = |parent| entry(30, false, &[("x", parent)]);

    let not_in_the_list = of(vec![file(Some(1))]);
    assert_eq!(reason(&not_in_the_list), "a name is not in a folder");
    let in_a_file = of(vec![file(None), file(Some(0))]);
    assert_eq!(reason(&in_a_file), "a name is not in a folder");

    let in_itself = of(vec![folder(Some(0))]);
    assert_eq!(reason(&in_itself), "folders without end");
    let in_each_other = of(vec![folder(None), folder(Some(2)), folder(Some(1))]);
    assert_eq!(reason(&in_each_other), "folders without end");

    // Very deep, with the top folder first and last.
    let forwards = |count: usize| (0..count).map(|at| folder(at.checked_sub(1)));
    let backwards = |count| (1..=count).map(move |at| folder((at < count).then_some(at)));
    assert!(read(&of(forwards(32_767).collect())).is_ok());
    assert!(read(&of(backwards(32_767).collect())).is_ok());
    let too_deep = [
        of(forwards(32_768).collect()),
        of(backwards(32_768).collect()),
    ];
    for bytes in too_deep {
        assert_eq!(reason(&bytes), "folders without end");
    }
}

#[test]
fn another_program_or_version() {
    let good = message(&listing());
    let mut bytes = good.clone();
    bytes[0] = b'X';
    assert_eq!(reason(&bytes), "it does not start as it should");
    let mut bytes = good.clone();
    bytes[8] += 1;
    let newer = message::VERSION + 1;
    assert!(matches!(read(&bytes), Err(HelperError::WrongVersion(v)) if v == newer));
    let mut bytes = good;
    bytes[12] = 9;
    assert_eq!(reason(&bytes), "unknown outcome");
}

#[test]
fn how_far_it_is_always_goes_up() {
    let with = |messages: &[(u64, u64)]| {
        let good = message(&listing());
        let mut bytes = good[..12].to_vec();
        for &(done, total) in messages {
            message::write_progress(&mut bytes, done, total).unwrap();
        }
        bytes.extend(&good[12..]);
        bytes
    };
    let good = with(&[(1, 100), (2, 100), (90, 90)]);
    assert_eq!(read(&good).unwrap().entries, listing().entries);
    let too_many = u64::from(u32::MAX) + 1;
    for bad in [
        &[(0, 100)][..],
        &[(5, 100), (5, 100)],
        &[(5, 100), (4, 100)],
        &[(101, 100)],
        &[(1, too_many)],
        &[(u64::MAX, u64::MAX)],
    ] {
        assert_eq!(reason(&with(bad)), "it goes backwards or too far");
    }

    let mut heard = 0;
    let result = message::read(&mut &*good, 'C', |_| {
        heard += 1;
        ControlFlow::Break(())
    });
    assert!(matches!(result, Err(HelperError::Cancelled)));
    assert_eq!(heard, 1);
}

#[test]
fn failures_arrive_as_the_right_error() {
    let send = |error: Error| {
        let mut bytes = Vec::new();
        message::write_start(&mut bytes).unwrap();
        message::write_failure(&mut bytes, &error).unwrap();
        read(&bytes).unwrap_err()
    };
    let windows = |code| Error::Io(io::Error::from_raw_os_error(code));
    assert!(matches!(send(windows(2)), HelperError::NoSuchDrive('C')));
    assert!(matches!(send(Error::NotNtfs), HelperError::NotNtfs('C')));
    let HelperError::Unreadable(text) = send(windows(5)) else {
        panic!("access denied");
    };
    assert!(text.contains("os error 5"), "{text}");

    // Reasons are cut to the longest text that the reader takes.
    let long = Error::Io(io::Error::other("ü".repeat(5000)));
    assert!(matches!(send(long), HelperError::Unreadable(text) if text.len() > 700));
}

#[test]
fn a_silent_helper_is_not_a_stopped_one() {
    struct Silent;
    impl Read for Silent {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::TimedOut.into())
        }
    }
    let result = message::read(&mut Silent, 'C', |_| ControlFlow::Continue(()));
    assert!(matches!(result, Err(HelperError::NoAnswer)));
}
