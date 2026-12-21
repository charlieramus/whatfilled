//! NTFS volumes that never existed, as bytes in memory:
//!
//! - [`build`]: the pieces that a volume is made of, for tests.
//! - [`disk`]: a whole disk with a few thousand files, for the demo, and [`disk_later`]: the same
//!   disk with some changes, to compare.
//!
//! Nothing here reads anything from outside, so wrong numbers are mistakes in our own code, and
//! panic.

#![forbid(unsafe_code)]

pub mod build;
mod disk;

pub use disk::{DISK_SIZE, disk, disk_later};
