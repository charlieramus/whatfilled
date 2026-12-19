//! Starting a helper and getting its answer through a real pipe, without the admin prompt.
//!
//! For helpers that misbehave, this program starts itself again, and `fake_helper` plays the part.

use std::fs::OpenOptions;
use std::io::Write;
use std::os::windows::io::OwnedHandle;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use whatfilled_helper::{HelperError, Limits, PIPE_PREFIX, message, read_drive, receive_from};
use whatfilled_ntfs::{Entry, FileReference, Listing, Name};

const REAL: &str = env!("CARGO_BIN_EXE_whatfilled-helper");
const PART: &str = "WHATFILLED_TEST_PART";
const PIPE: &str = "WHATFILLED_TEST_PIPE";

const SHORT: Limits = Limits {
    connect: Duration::from_millis(700),
    silence: Duration::from_millis(700),
};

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

fn start_fake(part: &str, id: &str) -> OwnedHandle {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "fake_helper"])
        .env(PART, part)
        .env(PIPE, format!("{PIPE_PREFIX}{id}"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
        .into()
}

fn fake(part: &str, limits: Limits) -> Result<Listing, HelperError> {
    receive_from('C', limits, |id| Ok(start_fake(part, id)))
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
    let ended = receive_from('C', Limits::default(), |_| {
        let refused = Command::new(REAL).stderr(Stdio::null()).spawn();
        Ok(refused.unwrap().into())
    });
    assert!(matches!(ended, Err(HelperError::Stopped)));
    assert!(started.elapsed() < Duration::from_secs(25));
}

#[test]
fn a_program_that_we_did_not_start_is_refused() {
    let result = receive_from('C', Limits::default(), |id| {
        // This test itself connects first, and not the process that it claims to have started.
        let stranger = OpenOptions::new()
            .write(true)
            .open(format!("{PIPE_PREFIX}{id}"))
            .unwrap();
        std::mem::forget(stranger);
        Ok(start_fake("never connects", id))
    });
    assert!(matches!(result, Err(HelperError::Stranger)));
}

#[test]
fn the_pipe_takes_one_program_and_only_to_write() {
    let result = receive_from('C', Limits::default(), |id| {
        let name = format!("{PIPE_PREFIX}{id}");
        assert!(OpenOptions::new().read(true).open(&name).is_err());
        let first = OpenOptions::new().write(true).open(&name).unwrap();
        assert!(OpenOptions::new().write(true).open(&name).is_err());
        drop(first);
        Err(HelperError::Declined)
    });
    assert!(matches!(result, Err(HelperError::Declined)));
}

#[test]
fn the_real_helper_says_that_there_is_no_such_drive() {
    let letter = free_letter();
    let result = receive_from(letter, Limits::default(), |id| {
        let helper = Command::new(REAL).args([&letter.to_string(), id]).spawn();
        Ok(helper.unwrap().into())
    });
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
    let result = read_drive(letter.to_ascii_lowercase(), || panic!("a prompt"));
    assert!(matches!(result, Err(HelperError::NoSuchDrive(l)) if l == letter));
    // The helper is not next to this test program. The system drive always exists.
    let result = read_drive('C', || panic!("a prompt"));
    assert!(matches!(result, Err(HelperError::HelperMissing(_))));
}
