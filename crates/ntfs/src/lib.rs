//! Read-only NTFS parser for WhatFilled.
//!
//! Bytes of an NTFS volume in; a list of files with sizes, paths and dates out.
//! Nothing is implemented yet.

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
