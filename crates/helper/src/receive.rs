use std::io::BufReader;
use std::ops::ControlFlow;
use std::os::windows::io::OwnedHandle;
use std::time::Duration;

use whatfilled_ntfs::Listing;

use crate::windows::{self, Pipe};
use crate::{HelperError, PIPE_PREFIX, Progress, message};

/// How long to wait before giving up.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// For the helper to connect, after the admin prompt is accepted.
    pub connect: Duration,
    /// For the next part of the answer. The helper says how far it is several times a second, but
    /// Windows can try for minutes to read a bad spot on a disk.
    pub silence: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            connect: Duration::from_secs(60),
            silence: Duration::from_secs(20 * 60),
        }
    }
}

/// Lists everything on the drive with this letter. Windows shows its admin prompt for that, right
/// after `before_prompt` is called. After that, `watch` hears several times a second how far it is. If
/// it answers with `Break`, or if this program ends, the helper notices and stops.
///
/// The program `whatfilled-helper.exe` must be in the same folder as the one that calls this.
///
/// # Errors
/// See [`HelperError`]. If it is clear that there is nothing to read, there is no prompt.
pub fn read_drive(
    letter: char,
    before_prompt: impl FnOnce(),
    watch: impl FnMut(Progress) -> ControlFlow<()>,
) -> Result<Listing, HelperError> {
    let letter = letter.to_ascii_uppercase();
    windows::check_drive(letter)?;
    let mut helper = std::env::current_exe().map_err(HelperError::Windows)?;
    helper.set_file_name("whatfilled-helper.exe");
    if !helper.is_file() {
        return Err(HelperError::HelperMissing(helper));
    }
    let start = |id: &str| {
        before_prompt();
        windows::start_as_admin(&helper, &format!("{letter} {id}"))
    };
    receive_from(letter, Limits::default(), start, watch)
}

/// The same, without the checks and the prompt: `start` gets the random part of the pipe name,
/// starts a program that answers there, and returns its process.
///
/// # Errors
/// What `start` returns, and everything that can go wrong after that.
pub fn receive_from(
    letter: char,
    limits: Limits,
    start: impl FnOnce(&str) -> Result<OwnedHandle, HelperError>,
    watch: impl FnMut(Progress) -> ControlFlow<()>,
) -> Result<Listing, HelperError> {
    let id = windows::random_id().map_err(HelperError::Windows)?;
    // It listens before the helper starts, because a helper can be done very quickly.
    let mut pipe = Pipe::listen(&format!("{PIPE_PREFIX}{id}")).map_err(HelperError::Windows)?;
    let helper = start(&id)?;
    let client = pipe.accept(&helper, limits.connect)?;
    // The name is random, but other programs can see the names of all pipes. While we hold on to
    // the process, no other one can get its number.
    if client != windows::process_id(&helper).map_err(HelperError::Windows)? {
        return Err(HelperError::Stranger);
    }
    pipe.set_limit(limits.silence);
    let mut pipe = BufReader::with_capacity(64 * 1024, pipe);
    message::read(&mut pipe, letter, watch)
}
