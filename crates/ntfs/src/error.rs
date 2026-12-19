use std::fmt;
use std::io;

/// Why something on the volume could not be read.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The disk or image could not be read.
    Io(io::Error),
    /// The volume does not start with an NTFS boot sector.
    NotNtfs,
    /// The boot sector is NTFS, but a value in it makes no sense. Names the value.
    BadBootSector(&'static str),
    /// Fewer bytes were given than the structure needs.
    Truncated { needed: usize, got: usize },
    /// The record does not start with `FILE`. Holds the four bytes found instead.
    BadSignature([u8; 4]),
    /// The last two bytes of a 512-byte block do not match the record's update sequence
    /// number, so the record was only partly written. Blocks are counted from 0.
    TornRecord { block: usize },
    /// The record has a value that makes no sense. Names the value.
    BadRecord(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "could not read the volume: {e}"),
            Error::NotNtfs => write!(f, "not an NTFS volume"),
            Error::BadBootSector(what) => write!(f, "bad boot sector: {what}"),
            Error::Truncated { needed, got } => {
                write!(f, "cut short: needed {needed} bytes, got {got}")
            }
            Error::BadSignature(found) => {
                write!(f, "not a file record: starts with {}", found.escape_ascii())
            }
            Error::TornRecord { block } => {
                write!(
                    f,
                    "partly written file record: block {block} is out of date"
                )
            }
            Error::BadRecord(what) => write!(f, "bad file record: {what}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Error::Io(e)
    }
}
