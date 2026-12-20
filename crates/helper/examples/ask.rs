//! Lists a live drive through the admin prompt, and prints numbers only. It never prints a name.
//!
//!     cargo build --release -p whatfilled-helper --bins --example ask
//!     copy target\release\whatfilled-helper.exe target\release\examples
//!     target\release\examples\ask.exe C

use std::ops::ControlFlow;
use std::time::Instant;

fn main() {
    let letter = std::env::args().nth(1).and_then(|text| text.chars().next());
    let started = Instant::now();
    match whatfilled_helper::read_drive(letter.unwrap_or('C'), || (), |_| ControlFlow::Continue(()))
    {
        Ok(listing) => {
            println!("files and folders  {}", listing.entries.len());
            println!("unreadable records {}", listing.unreadable.len());
            println!("total on disk      {}", listing.total_on_disk());
        }
        Err(error) => println!("error: {error}"),
    }
    println!("seconds            {:.1}", started.elapsed().as_secs_f64());
}
