//! WhatFilled in a browser: the parser, the two answers and the treemap are the real ones, and only the
//! disk is made up.

#![deny(unsafe_code)]

use wasm_bindgen::prelude::*;
use whatfilled_bridge::{Session, Space, from_milliseconds};
use whatfilled_made_up::{DISK_SIZE, disk};
use whatfilled_ntfs::{Error, Volume};

/// The made-up disk, read.
#[wasm_bindgen]
pub struct Demo(Session);

#[wasm_bindgen]
impl Demo {
    /// Makes the disk and reads it. `now` is what `Date.now()` gives, and the story on the disk
    /// counts back from there.
    #[wasm_bindgen(constructor)]
    pub fn new(now: f64) -> Result<Demo, String> {
        read(now).map_err(|error| error.to_string())
    }

    /// See `whatfilled_bridge`.
    pub fn ask(&mut self, question: &str) -> String {
        self.0.ask(question)
    }
}

fn read(now: f64) -> Result<Demo, Error> {
    let now = from_milliseconds(now as i64);
    let image = disk(now);
    let listing = Volume::open(image.as_slice())?.list();
    // Only files take space on this disk.
    let files = listing.entries.iter().filter(|entry| !entry.is_directory);
    let used: u64 = files.map(|file| file.on_disk).sum();
    let space = Space {
        free: DISK_SIZE.saturating_sub(used),
        total: DISK_SIZE,
    };
    Ok(Demo(Session::new(listing, 'C', now, Some(space))))
}
