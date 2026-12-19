//! Prints the files in an NTFS image as tab-separated text, for checking by eye.
//!
//!     cargo run --example list -- crates/ntfs/tests/fixtures/basic.ntfs.gz
//!
//! The image is the bytes of one NTFS volume, not of a whole disk. `.gz` is unpacked first.

use flate2::read::GzDecoder;
use std::error::Error;
use std::io::{self, BufWriter, Read, Write};
use whatfilled_ntfs::Volume;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).ok_or("usage: list <image>")?;
    let mut image = std::fs::read(&path)?;
    if path.ends_with(".gz") {
        let mut unpacked = Vec::new();
        GzDecoder::new(image.as_slice()).read_to_end(&mut unpacked)?;
        image = unpacked;
    }

    let listing = Volume::open(image.as_slice())?.list();
    let mut out = BufWriter::new(io::stdout().lock());
    writeln!(out, "created\tfirst_created\tmodified\tsize\ton_disk\tpath")?;
    for entry in &listing.entries {
        for (name, path) in entry.names.iter().zip(listing.paths(entry)) {
            writeln!(
                out,
                "{}\t{}\t{}\t{}\t{}\t{path}{}",
                date(entry.created),
                date(name.created),
                date(entry.modified),
                entry.size,
                entry.on_disk,
                if entry.is_directory { "\\" } else { "" },
            )?;
        }
    }
    out.flush()?;
    eprintln!(
        "{} files and folders, {} bytes on disk, {} records could not be read",
        listing.entries.len(),
        listing.total_on_disk(),
        listing.unreadable.len()
    );
    for (record, error) in &listing.unreadable {
        eprintln!("record {record}: {error}");
    }
    Ok(())
}

/// Turns a FILETIME (100 ns units since 1601-01-01 UTC) into a date and time in UTC.
fn date(filetime: u64) -> String {
    let seconds = filetime / 10_000_000;
    let (hour, minute, second) = (seconds / 3600 % 24, seconds / 60 % 60, seconds % 60);

    // Counted in years that start on 1 March, so that a leap day is the last day of its year.
    // 1601-01-01 is 306 days after 1600-03-01, where a 400-year cycle starts.
    let days = seconds / 86_400 + 306;
    let (cycle, day) = (days / 146_097, days % 146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day_of_month = day - (153 * month + 2) / 5 + 1;
    let (month, next_year) = if month < 10 {
        (month + 3, 0)
    } else {
        (month - 9, 1)
    };
    let year = 1600 + cycle * 400 + year + next_year;
    format!("{year:04}-{month:02}-{day_of_month:02} {hour:02}:{minute:02}:{second:02}")
}
