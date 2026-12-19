//! Reads a live NTFS drive for WhatFilled. Windows only.

#![forbid(unsafe_code)]
// What is on the drive is untrusted input, so library code must return errors, not panic.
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

#[cfg(not(windows))]
compile_error!("whatfilled-helper reads live Windows drives, so it only builds for Windows");

mod drive;

pub use drive::{SectorReader, Source};
