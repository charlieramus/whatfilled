//! What the helper sends. All numbers are little-endian.
//!
//! | Part | Contents |
//! |---|---|
//! | Start | `WHATFILL`, then the version of this format: 4 bytes |
//! | How far it is | Any number of times: 1 byte, always 4, then how many records of the index are done, and how many there are: 8 bytes each. Always more than the time before |
//! | Outcome | 1 byte: 0 = a list follows, 1 = no such drive, 2 = not NTFS, 3 = a reason follows, as a text |
//! | Files | How many: 8 bytes. Then each file and folder |
//! | Unreadable records | How many: 8 bytes. Then the number of each: 8 bytes, and the Windows error, or 0 if the record is damaged: 4 bytes |
//!
//! A file or folder is its record number (8), its sequence (2), 1 for a folder or else 0 (1), the
//! created and modified dates, the size and the size on disk (8 each), its names, and its alternate
//! data streams. Names and streams start with how many there are (8). A name is a text, its created
//! date (8) and the position of its folder in the list (8, all bits set if unknown). A stream is a
//! text, a size and a size on disk (8 each). A text is its length in bytes (4), then UTF-8.
//!
//! The reader does not trust any of it.

use std::io::{self, ErrorKind, Read, Write};
use std::ops::ControlFlow;
use whatfilled_ntfs::{AlternateStream, Entry, Error, FileReference, Listing, Name};

use crate::{HelperError, Progress, Step};

const MAGIC: &[u8; 8] = b"WHATFILL";
/// Goes up with every change to the format.
pub const VERSION: u32 = 2;

const LISTING: u8 = 0;
const NO_SUCH_DRIVE: u8 = 1;
const NOT_NTFS: u8 = 2;
const OTHER: u8 = 3;
const PROGRESS: u8 = 4;

/// Stands for an unknown folder.
const NO_PARENT: u64 = u64::MAX;
/// NTFS cannot have more files than this.
const MAX_COUNT: u64 = u32::MAX as u64;
/// The most things to reserve memory for before any of them has arrived.
const RESERVE_FIRST: usize = 64 * 1024;
/// A name has at most 255 UTF-16 units, and each takes at most 3 bytes in UTF-8.
const MAX_TEXT: usize = 255 * 3;
/// Folders inside each other. Windows does not allow paths longer than this many characters.
const MAX_DEPTH: usize = 32_767;
/// How many files arrive between two reports to the user.
const REPORT_EVERY: usize = 16 * 1024;

/// # Errors
/// If writing fails.
pub fn write_start(to: &mut impl Write) -> io::Result<()> {
    to.write_all(MAGIC)?;
    to.write_all(&VERSION.to_le_bytes())
}

/// How many records of the index the helper has read.
///
/// # Errors
/// If writing fails, which also means that nobody wants the list any more.
pub fn write_progress(to: &mut impl Write, done: u64, total: u64) -> io::Result<()> {
    to.write_all(&[PROGRESS])?;
    write_u64(to, done)?;
    write_u64(to, total)
}

/// # Errors
/// If writing fails.
pub fn write_failure(to: &mut impl Write, error: &Error) -> io::Result<()> {
    match error {
        Error::Io(e) if e.kind() == ErrorKind::NotFound => to.write_all(&[NO_SUCH_DRIVE]),
        Error::NotNtfs => to.write_all(&[NOT_NTFS]),
        other => {
            to.write_all(&[OTHER])?;
            let reason = other.to_string();
            let end = reason.floor_char_boundary(MAX_TEXT);
            write_text(to, reason.get(..end).unwrap_or_default())
        }
    }
}

/// # Errors
/// If writing fails.
pub fn write_listing(to: &mut impl Write, listing: &Listing) -> io::Result<()> {
    to.write_all(&[LISTING])?;
    write_u64(to, listing.entries.len() as u64)?;
    for entry in &listing.entries {
        write_u64(to, entry.reference.record)?;
        to.write_all(&entry.reference.sequence.to_le_bytes())?;
        to.write_all(&[u8::from(entry.is_directory)])?;
        for number in [entry.created, entry.modified, entry.size, entry.on_disk] {
            write_u64(to, number)?;
        }
        write_u64(to, entry.names.len() as u64)?;
        for name in &entry.names {
            write_text(to, &name.text)?;
            write_u64(to, name.created)?;
            write_u64(to, name.parent.map_or(NO_PARENT, |at| at as u64))?;
        }
        write_u64(to, entry.alternate_streams.len() as u64)?;
        for stream in &entry.alternate_streams {
            write_text(to, &stream.name)?;
            write_u64(to, stream.size)?;
            write_u64(to, stream.on_disk)?;
        }
    }
    write_u64(to, listing.unreadable.len() as u64)?;
    for (record, error) in &listing.unreadable {
        write_u64(to, *record)?;
        let code = match error {
            Error::Io(e) => e.raw_os_error().unwrap_or(0),
            _ => 0,
        };
        to.write_all(&code.to_le_bytes())?;
    }
    Ok(())
}

fn write_u64(to: &mut impl Write, number: u64) -> io::Result<()> {
    to.write_all(&number.to_le_bytes())
}

fn write_text(to: &mut impl Write, text: &str) -> io::Result<()> {
    to.write_all(&(text.len() as u32).to_le_bytes())?;
    to.write_all(text.as_bytes())
}

/// Reads everything that the helper sends about the drive with this letter. `watch` hears how far
/// it is, and can stop it.
///
/// In the result, the reason for an unreadable record is only [`Error::Io`] or a general
/// [`Error::BadRecord`]. Going from any entry to its parent again and again always ends.
///
/// # Errors
/// If the helper sent one instead of a list, or if anything in the message makes no sense.
pub fn read(
    from: &mut impl Read,
    letter: char,
    mut watch: impl FnMut(Progress) -> ControlFlow<()>,
) -> Result<Listing, HelperError> {
    if &read_array(from)? != MAGIC {
        return Err(HelperError::BadMessage("it does not start as it should"));
    }
    let version = u32::from_le_bytes(read_array(from)?);
    if version != VERSION {
        return Err(HelperError::WrongVersion(version));
    }
    let mut before = 0;
    loop {
        match read_array(from)? {
            [PROGRESS] => {}
            [LISTING] => break,
            [NO_SUCH_DRIVE] => return Err(HelperError::NoSuchDrive(letter)),
            [NOT_NTFS] => return Err(HelperError::NotNtfs(letter)),
            [OTHER] => return Err(HelperError::Unreadable(read_text(from)?.into())),
            _ => return Err(HelperError::BadMessage("unknown outcome")),
        }
        let (done, total) = (read_u64(from)?, read_u64(from)?);
        // So this ends at some time, whatever arrives.
        if done <= before || done > total || total > MAX_COUNT {
            return Err(HelperError::BadMessage("it goes backwards or too far"));
        }
        before = done;
        report(&mut watch, Step::Reading, done, total)?;
    }
    let listing = Listing {
        entries: read_many(from, read_entry, |done, total| {
            report(&mut watch, Step::Receiving, done as u64, total as u64)
        })?,
        unreadable: read_many(from, read_unreadable, |_, _| Ok(()))?,
    };
    if from.read(&mut [0])? != 0 {
        return Err(HelperError::BadMessage("there is more after the end"));
    }
    check_parents(&listing.entries)?;
    Ok(listing)
}

fn report(
    watch: &mut impl FnMut(Progress) -> ControlFlow<()>,
    step: Step,
    done: u64,
    total: u64,
) -> Result<(), HelperError> {
    match watch(Progress { step, done, total }) {
        ControlFlow::Continue(()) => Ok(()),
        ControlFlow::Break(()) => Err(HelperError::Cancelled),
    }
}

fn read_entry(from: &mut impl Read) -> Result<Entry, HelperError> {
    Ok(Entry {
        reference: FileReference {
            record: read_u64(from)?,
            sequence: u16::from_le_bytes(read_array(from)?),
        },
        is_directory: match read_array(from)? {
            [0] => false,
            [1] => true,
            _ => return Err(HelperError::BadMessage("neither a file nor a folder")),
        },
        created: read_u64(from)?,
        modified: read_u64(from)?,
        size: read_u64(from)?,
        on_disk: read_u64(from)?,
        names: read_many(from, read_name, |_, _| Ok(()))?.into(),
        alternate_streams: read_many(from, read_stream, |_, _| Ok(()))?.into(),
    })
}

fn read_name(from: &mut impl Read) -> Result<Name, HelperError> {
    Ok(Name {
        text: read_text(from)?,
        created: read_u64(from)?,
        parent: match read_u64(from)? {
            NO_PARENT => None,
            // Too large a position is refused later, with all others that do not exist.
            at => Some(usize::try_from(at).unwrap_or(usize::MAX)),
        },
    })
}

fn read_stream(from: &mut impl Read) -> Result<AlternateStream, HelperError> {
    Ok(AlternateStream {
        name: read_text(from)?.into(),
        size: read_u64(from)?,
        on_disk: read_u64(from)?,
    })
}

fn read_unreadable(from: &mut impl Read) -> Result<(u64, Error), HelperError> {
    let record = read_u64(from)?;
    let error = match i32::from_le_bytes(read_array(from)?) {
        0 => Error::BadRecord("damaged"),
        code => Error::Io(io::Error::from_raw_os_error(code)),
    };
    Ok((record, error))
}

/// Reads how many there are, then each of them. Memory is only reserved for as many as have
/// already arrived, so a count that is too large cannot take much. From time to time, `check` hears
/// how many there are so far, and can end it.
fn read_many<R: Read, T>(
    from: &mut R,
    read_one: fn(&mut R) -> Result<T, HelperError>,
    mut check: impl FnMut(usize, usize) -> Result<(), HelperError>,
) -> Result<Vec<T>, HelperError> {
    let count = read_u64(from)?;
    let count = usize::try_from(count)
        .ok()
        .filter(|_| count <= MAX_COUNT)
        .ok_or(HelperError::BadMessage("a count is too large"))?;
    let mut all = Vec::new();
    while all.len() < count {
        if all.len() % REPORT_EVERY == REPORT_EVERY - 1 {
            check(all.len(), count)?;
        }
        if all.len() == all.capacity() {
            let more = (count - all.len()).min(all.len().max(RESERVE_FIRST));
            all.try_reserve_exact(more)
                .map_err(|_| HelperError::Windows(ErrorKind::OutOfMemory.into()))?;
        }
        all.push(read_one(from)?);
    }
    Ok(all)
}

fn read_text(from: &mut impl Read) -> Result<Box<str>, HelperError> {
    let length = u32::from_le_bytes(read_array(from)?);
    let mut bytes = [0; MAX_TEXT];
    let bytes = usize::try_from(length)
        .ok()
        .and_then(|length| bytes.get_mut(..length))
        .ok_or(HelperError::BadMessage("a text is too long"))?;
    from.read_exact(bytes)?;
    let text = str::from_utf8(bytes).map_err(|_| HelperError::BadMessage("a text is not UTF-8"))?;
    Ok(text.into())
}

fn read_u64(from: &mut impl Read) -> Result<u64, HelperError> {
    Ok(u64::from_le_bytes(read_array(from)?))
}

fn read_array<const N: usize>(from: &mut impl Read) -> Result<[u8; N], HelperError> {
    let mut bytes = [0; N];
    from.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// Every parent must be a folder in the list, and no folder may be inside itself. Otherwise,
/// making a path would never end.
fn check_parents(entries: &[Entry]) -> Result<(), HelperError> {
    for name in entries.iter().flat_map(|entry| &entry.names) {
        let parent = name.parent.map(|at| entries.get(at));
        if parent.is_some_and(|folder| !folder.is_some_and(|folder| folder.is_directory)) {
            return Err(HelperError::BadMessage("a name is not in a folder"));
        }
    }
    // Paths use the first name of each folder.
    let parent = |at: usize| entries.get(at)?.names.first()?.parent;
    let mut depths = vec![0; entries.len()]; // 0 = not known yet
    let mut way = Vec::new();
    for start in 0..entries.len() {
        // Go up to the top, or to a folder that was seen before. Then give each its depth.
        way.clear();
        let mut next = Some(start);
        while let Some(at) = next.filter(|&at| depths.get(at) == Some(&0)) {
            if way.len() > MAX_DEPTH {
                return Err(HelperError::BadMessage("folders without end"));
            }
            way.push(at);
            next = parent(at);
        }
        let mut depth = next.and_then(|at| depths.get(at)).map_or(0, |depth| *depth);
        for &at in way.iter().rev() {
            depth += 1;
            if depth > MAX_DEPTH {
                return Err(HelperError::BadMessage("folders without end"));
            }
            if let Some(known) = depths.get_mut(at) {
                *known = depth;
            }
        }
    }
    Ok(())
}
