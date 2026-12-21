//! WhatFilled in a browser: the parser, the answers and the treemap are the real ones, and only the
//! disk is made up.

#![deny(unsafe_code)]

use wasm_bindgen::prelude::*;
use whatfilled_bridge::{Earlier, Session, Space, from_milliseconds};
use whatfilled_made_up::{DISK_SIZE, disk, disk_later};
use whatfilled_ntfs::{Error, Listing, Volume};

/// The made-up disk, read.
#[wasm_bindgen]
pub struct Demo(Session);

#[wasm_bindgen]
impl Demo {
    /// Makes the disk and reads it. `now` is what `Date.now()` gives, and the story on the disk
    /// counts back from there.
    #[wasm_bindgen(constructor)]
    pub fn new(now: f64) -> Result<Demo, String> {
        let session = read(disk, now, None).map_err(|error| error.to_string())?;
        Ok(Demo(session))
    }

    /// Reads the disk again, as it is a little later, and compares it with this reading. As in the
    /// window, this reading is kept small, and its list is gone while the disk is read. If that
    /// fails, nothing is kept: the demo has an empty disk until it is made again.
    pub fn again(&mut self, now: f64) -> Result<(), String> {
        let earlier = self.0.keep();
        let nothing = Listing {
            entries: Vec::new(),
            unreadable: Vec::new(),
        };
        self.0 = Session::new(nothing, 'C', 0, None, None);
        self.0 = read(disk_later, now, Some(earlier)).map_err(|error| error.to_string())?;
        Ok(())
    }

    /// See `whatfilled_bridge`.
    pub fn ask(&mut self, question: &str) -> String {
        self.0.ask(question)
    }
}

fn read(make: fn(u64) -> Vec<u8>, now: f64, earlier: Option<Earlier>) -> Result<Session, Error> {
    let now = from_milliseconds(now as i64);
    let image = make(now);
    let listing = Volume::open(image.as_slice())?.list();
    // Only files take space on this disk.
    let files = listing.entries.iter().filter(|entry| !entry.is_directory);
    let used: u64 = files.map(|file| file.on_disk).sum();
    let space = Space {
        free: DISK_SIZE.saturating_sub(used),
        total: DISK_SIZE,
    };
    Ok(Session::new(listing, 'C', now, Some(space), earlier))
}
