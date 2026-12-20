//! Reads a live NTFS drive for WhatFilled. Windows only.
//!
//! [`read_drive`] is for a program that runs as a normal user. It starts the program in `main.rs`
//! as admin, and gets the list of files back from it through a named pipe.

#![deny(unsafe_code)]
// Only `windows.rs` may use it. `main.rs` forbids it.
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
mod error;
pub mod message;
mod receive;
mod windows;

pub use drive::{SectorReader, Source};
pub use error::HelperError;
pub use receive::{Limits, read_drive, receive_from};
pub use windows::{
    LocalTime, Space, drives, local_time, midnight, serial, show_in_explorer, space,
};

/// How far the helper is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub step: Step,
    pub done: u64,
    /// Never less than `done`.
    pub total: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The helper reads the drive's index. Counted in records, also those that are not in use.
    Reading,
    /// The list arrives from the helper. Counted in files and folders.
    Receiving,
}

/// What every pipe name of ours starts with. The rest is an [id](is_pipe_id).
pub const PIPE_PREFIX: &str = r"\\.\pipe\whatfilled-";

/// Whether this is the random part of a pipe name of ours: 32 digits, 0 to 9 and a to f.
pub fn is_pipe_id(text: &str) -> bool {
    text.len() == 32
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}
