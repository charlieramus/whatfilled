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
    /// The user did not want to wait for it.
    Cancelled,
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

const ISSUES: &str = "https://github.com/charlieramus/whatfilled/issues";

impl HelperError {
    /// What happened with this drive, and what to do next. For the user.
    pub fn explain(&self, letter: char) -> String {
        let (what, next) = match self {
            HelperError::Declined => (
                "Nothing was read, because the admin prompt was not accepted.".into(),
                "Try again and choose Yes.".into(),
            ),
            HelperError::HelperMissing(_) => (
                "whatfilled-helper.exe is missing.".into(),
                "Put all programs from the zip in the same folder.".into(),
            ),
            HelperError::WrongVersion(_) => (
                "The two programs are from different versions.".into(),
                "Take both from the same zip.".into(),
            ),
            HelperError::NoSuchDrive(_) => (
                format!("There is no drive {letter}: in this computer."),
                "Explorer shows which ones there are.".into(),
            ),
            HelperError::NetworkDrive(_) => (
                format!("{letter}: is a network drive."),
                "Run WhatFilled on the computer that the drive is in.".into(),
            ),
            HelperError::NotNtfs(_) => (
                format!(
                    "{letter}: is not an NTFS drive, so it has no index that WhatFilled can read."
                ),
                "Try another drive.".into(),
            ),
            HelperError::Unreadable(reason) => (
                format!("{letter}: can't be read: {reason}."),
                "Check that it opens in Explorer, then try again.".into(),
            ),
            HelperError::Cancelled => (
                "Nothing is shown, because it was cancelled.".into(),
                "Try again when you have time.".into(),
            ),
            other => (
                format!("It did not work: {other}."),
                format!("Try again. If it keeps happening, please report it: {ISSUES}"),
            ),
        };
        format!("{what} {next}")
    }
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
            HelperError::Cancelled => write!(f, "it was cancelled"),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_is_one_line_that_says_what_to_do() {
        let errors = [
            HelperError::Declined,
            HelperError::HelperMissing("x".into()),
            HelperError::WrongVersion(99),
            HelperError::NoSuchDrive('Q'),
            HelperError::NetworkDrive('Q'),
            HelperError::NotNtfs('Q'),
            HelperError::Unreadable("a reason".into()),
            HelperError::Cancelled,
            HelperError::Stopped,
            HelperError::NoAnswer,
            HelperError::BadMessage("a reason"),
            HelperError::Stranger,
            HelperError::Windows(io::Error::from_raw_os_error(5)),
        ];
        let next = ["Run ", "Put ", "Take ", "Explorer ", "Try ", "Check "];
        for error in errors {
            let text = error.explain('Q');
            assert!(!text.contains('\n'), "{text}");
            assert!(next.iter().any(|word| text.contains(word)), "{text}");
        }
    }
}
