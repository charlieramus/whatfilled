//! The `whatfilled` command. It runs as a normal user, and starts `whatfilled-helper.exe` as admin
//! to read the drive.

#![forbid(unsafe_code)]
// What is on the drive is untrusted input, so this must give errors, not panic.
// Tests are exempt: see clippy.toml.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable
)]

mod arguments;
mod report;
mod text;

use std::io::Write;
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use arguments::{Command, Since};
use whatfilled_arrivals::Period;
use whatfilled_helper::{HelperError, read_drive};

const HELP: &str = "\
Shows what arrived on a drive, and when.

  whatfilled C: --since 7d

--since takes days (7d), hours (24h) or a date (2026-12-01). Without it, you get 7 days.
--help shows this, and --version shows the version.

Windows asks for admin rights, because reading the drive's index needs them. WhatFilled only
reads. It never changes, deletes or uploads anything.
";

const ISSUES: &str = "https://github.com/charlieramus/whatfilled/issues";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|text| text.to_string_lossy().into_owned())
        .collect();
    let (letter, since) = match arguments::parse(&arguments, now()) {
        Ok(Command::Help) => return print(HELP),
        Ok(Command::Version) => {
            return print(concat!("whatfilled ", env!("CARGO_PKG_VERSION"), "\n"));
        }
        Ok(Command::Look(letter, since)) => (letter, since),
        Err(mistake) => {
            eprintln!("{}", text::safe(&mistake));
            return ExitCode::from(2);
        }
    };

    let before_prompt = || {
        eprintln!(
            "Windows will ask for admin rights, which reading the index of {letter}: needs. Nothing will be changed."
        );
        eprintln!("After that, a full drive can take a minute.\n");
    };
    match read_drive(letter, before_prompt) {
        Ok(listing) => {
            let now = now();
            let from = match since {
                Since::Ago(time) => now.saturating_sub(time),
                Since::Date(date) => date,
            };
            print(&report::report(&listing, letter, Period::since(from, now)))
        }
        Err(error) => {
            eprintln!("{}", text::safe(&explain(&error, letter)));
            ExitCode::FAILURE
        }
    }
}

/// Fails quietly if nobody reads it, as with `whatfilled C: | more` when `more` is closed.
fn print(text: &str) -> ExitCode {
    match std::io::stdout().lock().write_all(text.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

/// The current date as NTFS stores it: in 100 ns units since 1601.
fn now() -> u64 {
    let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH);
    let since_1601 = since_1970.unwrap_or_default() + Duration::from_secs(11_644_473_600);
    u64::try_from(since_1601.as_nanos() / 100).unwrap_or(u64::MAX)
}

/// What happened, and what to do next.
fn explain(error: &HelperError, letter: char) -> String {
    let (what, next) = match error {
        HelperError::Declined => (
            "Nothing was read, because the admin prompt was not accepted.".into(),
            "Run the command again and choose Yes.".into(),
        ),
        HelperError::HelperMissing(_) => (
            "whatfilled-helper.exe is missing.".into(),
            "Put both programs from the zip in the same folder.".into(),
        ),
        HelperError::WrongVersion(_) => (
            "The two programs are from different versions.".into(),
            "Take both from the same zip.".into(),
        ),
        HelperError::NoSuchDrive(_) => (
            format!("There is no drive {letter}: in this computer."),
            "Explorer shows which ones there are.".into(),
        ),
        HelperError::NetworkDrive(_) => (
            format!("{letter}: is a network drive."),
            "Run WhatFilled on the computer that the drive is in.".into(),
        ),
        HelperError::NotNtfs(_) => (
            format!("{letter}: is not an NTFS drive, so it has no index that WhatFilled can read."),
            "Try another drive.".into(),
        ),
        HelperError::Unreadable(reason) => (
            format!("{letter}: can't be read: {reason}."),
            "Check that it opens in Explorer, then try again.".into(),
        ),
        other => (
            format!("It did not work: {other}."),
            format!("Try again. If it keeps happening, please report it: {ISSUES}"),
        ),
    };
    format!("{what} {next}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_is_one_line_that_says_what_to_do() {
        let errors = [
            HelperError::Declined,
            HelperError::HelperMissing("x".into()),
            HelperError::WrongVersion(2),
            HelperError::NoSuchDrive('Q'),
            HelperError::NetworkDrive('Q'),
            HelperError::NotNtfs('Q'),
            HelperError::Unreadable("a reason".into()),
            HelperError::Stopped,
            HelperError::NoAnswer,
            HelperError::BadMessage("a reason"),
            HelperError::Stranger,
            HelperError::Windows(std::io::Error::from_raw_os_error(5)),
        ];
        let next = ["Run ", "Put ", "Take ", "Explorer ", "Try ", "Check "];
        for error in errors {
            let text = explain(&error, 'Q');
            assert!(!text.contains('\n'), "{text}");
            assert!(next.iter().any(|word| text.contains(word)), "{text}");
        }
    }
}
