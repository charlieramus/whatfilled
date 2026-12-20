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

use std::io::{IsTerminal, Write};
use std::ops::ControlFlow;
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use arguments::{Command, Since};
use whatfilled_arrivals::Period;
use whatfilled_helper::{Progress, Step, read_drive, space};

const HELP: &str = "\
Shows what arrived on a drive, and when.

  whatfilled C: --since 7d

--since takes days (7d), hours (24h) or a date (2026-12-01). Without it, you get 7 days.
--help shows this, and --version shows the version.

Windows asks for admin rights, because reading the drive's index needs them. WhatFilled only
reads. It never changes, deletes or uploads anything.
";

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
    let is_seen = std::io::stderr().is_terminal();
    let mut shown = String::new();
    let watch = |progress| {
        let text = how_far(progress);
        if is_seen && text != shown {
            eprint!("\r{text:<WIDTH$}");
            shown = text;
        }
        ControlFlow::Continue(())
    };
    let result = read_drive(letter, before_prompt, watch);
    if !shown.is_empty() {
        eprint!("\r{:WIDTH$}\r", ""); // The answer takes its place.
    }
    match result {
        Ok(listing) => {
            // Asked here, so that it belongs to the same moment as the list.
            let (now, space) = (now(), space(letter).ok());
            let from = match since {
                Since::Ago(time) => now.saturating_sub(time),
                Since::Date(date) => date,
            };
            let period = Period::since(from, now);
            print(&report::report(&listing, letter, period, space))
        }
        Err(error) => {
            eprintln!("{}", text::safe(&error.explain(letter)));
            ExitCode::FAILURE
        }
    }
}

/// Enough for everything that `how_far` writes.
const WIDTH: usize = 30;

fn how_far(Progress { step, done, total }: Progress) -> String {
    let what = match step {
        Step::Reading => "Reading the index",
        Step::Receiving => "Receiving the list",
    };
    format!("{what}: {}%", done.saturating_mul(100) / total.max(1))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_far_it_is_fits_in_its_place() {
        let far = |step, done, total| how_far(Progress { step, done, total });
        assert_eq!(far(Step::Reading, 1, 3), "Reading the index: 33%");
        assert_eq!(far(Step::Receiving, 0, 0), "Receiving the list: 0%");
        assert!(far(Step::Receiving, 9, 9).len() <= WIDTH);
    }
}
