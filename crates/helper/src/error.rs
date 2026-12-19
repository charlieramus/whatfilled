use std::fmt;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

/// Why there is no list of files.
#[derive(Debug)]
#[non_exhaustive]
pub enum HelperError {
    /// Somebody answered "No" to the admin prompt, or nobody answered it.
    Declined,
    /// The helper program is not where it should be.
    HelperMissing(PathBuf),
    /// The helper is from another version of WhatFilled. Holds the number of its format.
    WrongVersion(u32),
    NoSuchDrive(char),
    /// The drive is a folder on another computer.
    NetworkDrive(char),
    NotNtfs(char),
    /// The helper could not read the drive. Holds its reason.
    Unreadable(String),
    /// The helper ended before it had sent everything.
    Stopped,
    /// The helper is running, but has not sent anything for a long time.
    NoAnswer,
    /// What arrived makes no sense. Says what was wrong.
    BadMessage(&'static str),
    /// Another program connected in place of the helper.
    Stranger,
    /// Windows refused something that is needed to start the helper or to talk to it.
    Windows(io::Error),
}

impl fmt::Display for HelperError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HelperError::Declined => write!(f, "the admin prompt was not accepted"),
            HelperError::HelperMissing(path) => write!(f, "{} is missing", path.display()),
            HelperError::WrongVersion(_) => {
                write!(f, "the helper is from another version of WhatFilled")
            }
            HelperError::NoSuchDrive(letter) => write!(f, "there is no drive {letter}:"),
            HelperError::NetworkDrive(letter) => {
                write!(
                    f,
                    "{letter}: is a network drive, not a drive in this computer"
                )
            }
            HelperError::NotNtfs(letter) => write!(f, "{letter}: is not an NTFS drive"),
            HelperError::Unreadable(reason) => write!(f, "{reason}"),
            HelperError::Stopped => write!(f, "the helper stopped before it was done"),
            HelperError::NoAnswer => write!(f, "the helper has stopped answering"),
            HelperError::BadMessage(what) => write!(f, "the helper's answer is damaged: {what}"),
            HelperError::Stranger => {
                write!(f, "another program connected in place of the helper")
            }
            HelperError::Windows(error) => write!(f, "could not start the helper: {error}"),
        }
    }
}

impl std::error::Error for HelperError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            HelperError::Windows(error) => Some(error),
            _ => None,
        }
    }
}

/// For errors while reading what the helper sends.
impl From<io::Error> for HelperError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            ErrorKind::UnexpectedEof => HelperError::Stopped,
            ErrorKind::TimedOut => HelperError::NoAnswer,
            _ => HelperError::Windows(error),
        }
    }
}
