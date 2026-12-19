//! Read-only NTFS parser for WhatFilled.
//!
//! Bytes of an NTFS volume in; a list of files with sizes, paths and dates out.
//! Start with [`Volume::open`] and [`Volume::list`]. `docs/ntfs-notes.md` explains the format.

#![forbid(unsafe_code)]
// Disk contents are untrusted input, so library code must return errors, not panic.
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

mod attribute;
mod boot;
mod bytes;
mod error;
mod listing;
mod read;
mod record;
mod runs;
mod values;
mod volume;

pub use attribute::{Attribute, Content, Extent};
pub use boot::BootSector;
pub use error::Error;
pub use listing::{AlternateStream, Entry, Listing, Name, UNKNOWN_LOCATION};
pub use read::ReadAt;
pub use record::{FileRecord, FileReference};
pub use runs::{Run, parse_runs};
pub use values::{FileName, StandardInfo};
pub use volume::{File, Stream, Volume};
