//! The only part of WhatFilled that runs as admin.
//!
//! It opens one drive for reading only, sends the list of its files to the program that started
//! it, and exits. What it sends is names, sizes and dates, never what is in a file. See
//! `message.rs` for the exact format.

#![forbid(unsafe_code)]

use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, ErrorKind, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::process::ExitCode;
use std::time::{Duration, Instant};
use whatfilled_helper::{PIPE_PREFIX, SectorReader, is_pipe_id, message};
use whatfilled_ntfs::{Error, Listing, Volume};

/// Whoever made the pipe can't find out who we are, and can't act with our rights.
const SECURITY_ANONYMOUS: u32 = 0;
/// The time between two messages about how far it is.
const PAUSE: Duration = Duration::from_millis(100);

fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let arguments: Option<Vec<&str>> = arguments.iter().map(|text| text.to_str()).collect();
    let Some((letter, id)) = arguments.as_deref().and_then(request) else {
        eprintln!(
            "This program is a part of WhatFilled. Start whatfilled-window.exe or whatfilled.exe instead."
        );
        return ExitCode::from(2);
    };
    match open_pipe(id).and_then(|pipe| answer(letter, pipe)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE, // The other side is gone, so there is nobody to tell.
    }
}

/// Accepts one drive letter and the random part of a pipe name, and nothing else. With a free
/// choice of name, somebody could have this program write to any file as admin.
fn request<'a>(arguments: &[&'a str]) -> Option<(char, &'a str)> {
    let [letter, id] = arguments else { return None };
    let mut letters = letter.chars();
    let letter = letters.next().filter(char::is_ascii_alphabetic)?;
    (letters.next().is_none() && is_pipe_id(id)).then_some((letter, *id))
}

fn open_pipe(id: &str) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        .security_qos_flags(SECURITY_ANONYMOUS)
        .open(format!("{PIPE_PREFIX}{id}"))
}

fn answer(letter: char, pipe: File) -> io::Result<()> {
    let mut pipe = BufWriter::with_capacity(64 * 1024, pipe);
    message::write_start(&mut pipe)?;
    pipe.flush()?; // A wrong version should show before the long wait.
    match list(letter, &mut pipe) {
        Ok(Some(listing)) => message::write_listing(&mut pipe, &listing)?,
        Ok(None) => return Err(ErrorKind::BrokenPipe.into()),
        Err(error) => message::write_failure(&mut pipe, &error)?,
    }
    pipe.flush()
}

/// `None` if the program that started this one is gone, or does not want the list any more. That
/// shows when the next message can't be sent.
fn list(letter: char, pipe: &mut impl Write) -> Result<Option<Listing>, Error> {
    let drive = SectorReader::open_drive(letter)?; // Opens it for reading only.
    let mut last = Instant::now();
    Ok(Volume::open(drive)?.list_while(|done, total| {
        if done == 0 || last.elapsed() < PAUSE {
            return true;
        }
        last = Instant::now();
        let sent = message::write_progress(pipe, done, total).and_then(|()| pipe.flush());
        sent.is_ok()
    }))
}

#[cfg(test)]
mod tests {
    use super::request;

    #[test]
    fn only_a_drive_letter_and_a_pipe_id_are_accepted() {
        let id = "0123456789abcdef0123456789abcdef";
        assert_eq!(request(&["C", id]), Some(('C', id)));
        assert_eq!(request(&["z", id]), Some(('z', id)));

        for letter in ["", "C:", "CC", "1", "é", "\\", r"\\.\C:", r"C:\x", " C"] {
            assert_eq!(request(&[letter, id]), None, "{letter}");
        }
        let long = format!("{id}0");
        let file = format!(r"\..\..\{}", &id[8..]);
        let others = [
            "",
            "0123",
            &long,
            &file,
            r"C:\Windows\System32\drivers\etc",
            "0123456789ABCDEF0123456789ABCDEF",
            "0123456789abcdef0123456789abcde\\",
            "0123456789abcdef0123456789abcde\0",
            "0123456789abcdef0123456789abcdé",
        ];
        for id in others {
            assert_eq!(request(&["C", id]), None, "{id}");
        }
        assert_eq!(request(&[]), None);
        assert_eq!(request(&["C"]), None);
        assert_eq!(request(&["C", id, id]), None);
    }
}
