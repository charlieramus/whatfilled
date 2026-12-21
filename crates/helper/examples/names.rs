//! Measures what it takes to keep the names of large files between two readings of a live drive. It
//! goes through the admin prompt and writes nothing to the disk.
//!
//!     cargo build --release -p whatfilled-helper --bins --example names
//!     copy target\release\whatfilled-helper.exe target\release\examples
//!     target\release\examples\names.exe C
//!
//! It prints numbers only, and never a name.

use std::error::Error;
use std::ops::ControlFlow;
use std::time::Instant;

use whatfilled_arrivals::{Before, NAMED};

fn main() -> Result<(), Box<dyn Error>> {
    let letter = std::env::args().nth(1).and_then(|text| text.chars().next());
    let letter = letter.unwrap_or('C');
    let listing = whatfilled_helper::read_drive(letter, || (), |_| ControlFlow::Continue(()))?;
    let started = Instant::now();
    let before = Before::new(&listing);
    let took = started.elapsed();

    let files = listing.entries.iter().filter(|entry| !entry.is_directory);
    let (mut all, mut large) = (0, 0);
    for file in files {
        all += file.on_disk;
        large += if file.on_disk >= NAMED {
            file.on_disk
        } else {
            0
        };
    }
    let (memory, names) = (before.memory(), before.memory_of_names());
    println!("files and folders        {}", before.len());
    println!("files of 1 MB or more    {}", before.named());
    let share = large as f64 * 100.0 / all.max(1) as f64;
    println!("  their share of bytes   {share:.1} %");
    println!("kept, without names      {} bytes", memory - names);
    println!("kept, with names         {memory} bytes");
    println!("  the names              {names} bytes");
    println!(
        "time to keep it          {:.0} ms",
        took.as_secs_f64() * 1e3
    );
    Ok(())
}
