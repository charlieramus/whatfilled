//! Starting a helper and getting its answer through a real pipe, without the admin prompt.
//!
//! For helpers that misbehave, this program starts itself again, and `fake_helper` plays the part.

use std::fs::OpenOptions;
use std::io::Write;
use std::ops::ControlFlow;
use std::os::windows::io::{AsHandle, OwnedHandle};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use whatfilled_helper::{
    HelperError, Limits, PIPE_PREFIX, Progress, Space, Step, drives, message, read_drive,
    receive_from, serial, show_in_explorer, space,
};
use whatfilled_ntfs::{Entry, FileReference, Listing, Name};

const REAL: &str = env!("CARGO_BIN_EXE_whatfilled-helper");
const PART: &str = "WHATFILLED_TEST_PART";
const PIPE: &str = "WHATFILLED_TEST_PIPE";

const SHORT: Limits = Limits {
    connect: Duration::from_millis(700),
    silence: Duration::from_millis(700),
};

fn go_on(_: Progress) -> ControlFlow<()> {
    ControlFlow::Continue(())
}

/// More than fits in the pipe at once.
fn large_list() -> Listing {
    let entry = |record| Entry {
        reference: FileReference {
            record,
            sequence: 1,
        },
        is_directory: false,
        created: 1,
        modified: 2,
        names: [Name {
            text: "a name of a normal length.txt".into(),
            created: 3,
            parent: None,
        }]
        .into(),
        size: 4,
        on_disk: 5,
        alternate_streams: Box::default(),
    };
    Listing {
        entries: (0..100_000).map(entry).collect(),
        unreadable: Vec::new(),
    }
}

/// Does nothing in a normal test run.
#[test]
fn fake_helper() {
    let (Ok(part), Ok(pipe)) = (std::env::var(PART), std::env::var(PIPE)) else {
        return;
    };
    if part == "never connects" {
        std::thread::sleep(Duration::from_secs(30));
        return;
    }
    let mut pipe = OpenOptions::new().write(true).open(pipe).unwrap();
    let mut bytes = Vec::new();
    message::write_start(&mut bytes).unwrap();
    if part == "reads for a long time" {
        pipe.write_all(&bytes).unwrap();
        for done in 1.. {
            // As the real one does, it stops when this fails.
            if message::write_progress(&mut pipe, done, 1_000_000).is_err() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    message::write_progress(&mut bytes, 50, 100).unwrap();
    message::write_listing(&mut bytes, &large_list()).unwrap();
    match part.as_str() {
        "works" => pipe.write_all(&bytes).unwrap(),
        "stops halfway" => pipe.write_all(&bytes[..bytes.len() / 2]).unwrap(),
        "goes silent" => {
            pipe.write_all(&bytes[..20]).unwrap();
            std::thread::sleep(Duration::from_secs(30));
        }
        "other version" => {
            bytes[8] = 99;
            let _ = pipe.write_all(&bytes);
        }
        other => panic!("{other}"),
    }
}

fn fake_command(part: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", "fake_helper"])
        .env(PART, part)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

fn start_fake(part: &str, id: &str) -> OwnedHandle {
    let mut command = fake_command(part);
    command.env(PIPE, format!("{PIPE_PREFIX}{id}"));
    command.spawn().unwrap().into()
}

fn fake(part: &str, limits: Limits) -> Result<Listing, HelperError> {
    receive_from('C', limits, |id| Ok(start_fake(part, id)), go_on)
}

fn start_real(letter: char, id: &str) -> Result<OwnedHandle, HelperError> {
    let helper = Command::new(REAL).args([&letter.to_string(), id]).spawn();
    Ok(helper.unwrap().into())
}

fn free_letter() -> char {
    ('D'..='Z')
        .rev()
        .find(|letter| !std::path::Path::new(&format!(r"{letter}:\")).exists())
        .unwrap()
}

#[test]
fn a_large_list_comes_through() {
    let found = fake("works", Limits::default()).unwrap();
    assert_eq!(found.entries, large_list().entries);
}

#[test]
fn it_says_how_far_it_is() {
    let mut heard = Vec::new();
    let start = |id: &str| Ok(start_fake("works", id));
    receive_from('C', Limits::default(), start, |progress| {
        heard.push(progress);
        ControlFlow::Continue(())
    })
    .unwrap();
    let first = Progress {
        step: Step::Reading,
        done: 50,
        total: 100,
    };
    assert_eq!(heard[0], first);
    assert!(heard.len() > 5);
    let receives = |p: &Progress| p.step == Step::Receiving && p.total == 100_000;
    assert!(heard[1..].iter().all(receives));
    assert!(heard.is_sorted_by_key(|p| (p.step == Step::Receiving, p.done)));
}

/// Starts a helper, and breaks off at the first message that `at` is true for. Returns what the
/// caller gets, and how long the helper went on after that.
fn break_off(mut helper: Command, at: fn(Progress) -> bool) -> (HelperError, Duration) {
    let mut child = None;
    let start = |id: &str| {
        helper.env(PIPE, format!("{PIPE_PREFIX}{id}"));
        if helper.get_program() == REAL {
            helper.args(["C", id]);
        }
        let started = child.insert(helper.spawn().unwrap());
        Ok(started.as_handle().try_clone_to_owned().unwrap())
    };
    let result = receive_from('C', Limits::default(), start, |progress| {
        if at(progress) {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    });
    let since = Instant::now();
    let mut child = child.unwrap();
    while child.try_wait().unwrap().is_none() {
        if since.elapsed() > Duration::from_secs(20) {
            child.kill().unwrap();
            panic!("the helper goes on");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    (result.unwrap_err(), since.elapsed())
}

#[test]
fn the_helper_stops_when_nobody_wants_the_list() {
    for (part, step) in [
        ("reads for a long time", Step::Reading),
        ("works", Step::Receiving),
    ] {
        let at = match step {
            Step::Reading => |p: Progress| p.step == Step::Reading,
            Step::Receiving => |p: Progress| p.step == Step::Receiving,
        };
        let (error, _) = break_off(fake_command(part), at);
        assert!(matches!(error, HelperError::Cancelled), "{part}: {error}");
    }
}

/// Reads the index of C: for a moment. This needs admin rights, which the CI machines have.
#[test]
fn the_real_helper_stops_when_nobody_wants_the_list() {
    let (error, time) = break_off(Command::new(REAL), |_| true);
    match error {
        HelperError::Cancelled => eprintln!("stopped after {time:?}"),
        HelperError::Unreadable(reason) if reason.contains("os error 5") => {
            assert!(std::env::var_os("CI").is_none(), "no admin rights");
            eprintln!("not tested, because this does not run as admin");
        }
        other => panic!("{other}"),
    }
}

#[test]
fn drives_have_a_reason_if_they_cannot_be_read() {
    let drives = drives();
    assert!(drives.iter().any(|(l, result)| *l == 'C' && result.is_ok()));
    assert!(drives.iter().all(|(l, _)| *l != free_letter()));
}

#[test]
fn how_full_a_drive_is() {
    let Space { free, total } = space('C').unwrap();
    // Windows needs more than 10 GB for itself.
    assert!(total > 10 << 30, "{total}");
    assert!(free < total, "{free} of {total}");
    assert_eq!(space('c').unwrap().total, total);
    for letter in [free_letter(), '1', '\\', '\0', 'é'] {
        assert!(space(letter).is_err(), "{letter:?}");
    }
}

#[test]
fn the_serial_number_of_a_drive() {
    let found = serial('C').unwrap();
    assert_eq!(serial('c').unwrap(), found);
    // As `vol` shows it, such as "1A2B-3C4D", in whatever language Windows speaks.
    let vol = Command::new("cmd")
        .args(["/c", "vol", "C:"])
        .output()
        .unwrap();
    let vol = String::from_utf8_lossy(&vol.stdout);
    let shown = vol.split_whitespace().last().unwrap().replace('-', "");
    assert_eq!(u32::from_str_radix(&shown, 16).unwrap(), found, "{vol}");
    for letter in [free_letter(), '1', '\\', '\0', 'é'] {
        assert!(serial(letter).is_err(), "{letter:?}");
    }
}

#[test]
fn numbers_that_make_no_sense_are_no_answer() {
    let space = |free, total| Space::new(free, total).map(|space| (space.free, space.total));
    assert_eq!(space(0, 1), Some((0, 1)));
    assert_eq!(space(1, 1), Some((1, 1)));
    assert_eq!(space(u64::MAX, u64::MAX), Some((u64::MAX, u64::MAX)));
    for (free, total) in [(0, 0), (1, 0), (2, 1), (u64::MAX, 1)] {
        assert_eq!(space(free, total), None, "{free} of {total}");
    }
}

#[test]
fn explorer_is_not_opened_for_a_file_that_is_gone() {
    let gone = std::env::temp_dir().join("whatfilled-was-never-there");
    let error = show_in_explorer(&gone).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn every_failure_is_an_error_and_none_hangs() {
    let started = Instant::now();
    let halfway = fake("stops halfway", Limits::default());
    assert!(matches!(halfway, Err(HelperError::Stopped)));
    let version = fake("other version", Limits::default());
    assert!(matches!(version, Err(HelperError::WrongVersion(99))));
    let silent = Limits {
        connect: Duration::from_secs(60),
        ..SHORT
    };
    let silent = fake("goes silent", silent);
    assert!(matches!(silent, Err(HelperError::NoAnswer)));
    let never = fake("never connects", SHORT);
    assert!(matches!(never, Err(HelperError::NoAnswer)));
    // A helper that ends without connecting. Waiting for the limit would take a minute.
    let refused = |_: &str| {
        let refused = Command::new(REAL).stderr(Stdio::null()).spawn();
        Ok(refused.unwrap().into())
    };
    let ended = receive_from('C', Limits::default(), refused, go_on);
    assert!(matches!(ended, Err(HelperError::Stopped)));
    assert!(started.elapsed() < Duration::from_secs(25));
}

#[test]
fn a_program_that_we_did_not_start_is_refused() {
    let start = |id: &str| {
        // This test itself connects first, and not the process that it claims to have started.
        let stranger = OpenOptions::new()
            .write(true)
            .open(format!("{PIPE_PREFIX}{id}"))
            .unwrap();
        std::mem::forget(stranger);
        Ok(start_fake("never connects", id))
    };
    let result = receive_from('C', Limits::default(), start, go_on);
    assert!(matches!(result, Err(HelperError::Stranger)));
}

#[test]
fn the_pipe_takes_one_program_and_only_to_write() {
    let start = |id: &str| {
        let name = format!("{PIPE_PREFIX}{id}");
        assert!(OpenOptions::new().read(true).open(&name).is_err());
        let first = OpenOptions::new().write(true).open(&name).unwrap();
        assert!(OpenOptions::new().write(true).open(&name).is_err());
        drop(first);
        Err(HelperError::Declined)
    };
    let result = receive_from('C', Limits::default(), start, go_on);
    assert!(matches!(result, Err(HelperError::Declined)));
}

#[test]
fn the_real_helper_says_that_there_is_no_such_drive() {
    let letter = free_letter();
    let result = receive_from(
        letter,
        Limits::default(),
        |id| start_real(letter, id),
        go_on,
    );
    assert!(matches!(result, Err(HelperError::NoSuchDrive(l)) if l == letter));
}

#[test]
fn the_real_helper_refuses_other_arguments() {
    let id = "0123456789abcdef0123456789abcdef";
    let file = std::env::temp_dir().join("whatfilled-must-not-be-written");
    std::fs::write(&file, "unchanged").unwrap();
    let path = file.to_str().unwrap();
    for arguments in [
        vec![],
        vec!["C"],
        vec!["C:", id],
        vec!["C", path],
        vec!["C", id, "more"],
    ] {
        let helper = Command::new(REAL).args(&arguments).output().unwrap();
        assert_eq!(helper.status.code(), Some(2), "{arguments:?}");
    }
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "unchanged");
    std::fs::remove_file(&file).unwrap();
    // The right form, but nobody made this pipe.
    let helper = Command::new(REAL).args(["C", id]).output().unwrap();
    assert_eq!(helper.status.code(), Some(1));
}

/// These must show before the admin prompt, or this test would open one.
#[test]
fn no_prompt_when_there_is_nothing_to_read() {
    let letter = free_letter();
    let result = read_drive(letter.to_ascii_lowercase(), || panic!("a prompt"), go_on);
    assert!(matches!(result, Err(HelperError::NoSuchDrive(l)) if l == letter));
    // The helper is not next to this test program. The system drive always exists.
    let result = read_drive('C', || panic!("a prompt"), go_on);
    assert!(matches!(result, Err(HelperError::HelperMissing(_))));
}
