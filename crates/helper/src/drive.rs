use std::fs::File;
use std::io::{self, ErrorKind};
use std::os::windows::fs::FileExt;

use whatfilled_ntfs::{BootSector, Error, ReadAt};

/// The largest sector that NTFS works with. Reading this much from the start of a volume is
/// allowed whatever its sector size is.
const LARGEST_SECTOR: usize = 4096;

/// Where bytes come from. It may refuse any read that is not made of whole sectors.
pub trait Source {
    /// Reads into `buf` from `offset`, and returns how many bytes it got. That can be less
    /// than asked for. 0 means that `offset` is at or past the end.
    fn read_some(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize>;
}

/// For a live volume, checked on a real drive with the `probe` example: Windows refuses a read
/// that is not made of whole sectors, cuts a read short at the end of the last whole cluster, and
/// gives 0 bytes after that.
impl Source for File {
    fn read_some(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        self.seek_read(buf, offset)
    }
}

/// Lets the parser read any range from a source that only hands out whole sectors.
pub struct SectorReader<S> {
    source: S,
    sector_size: usize,
}

impl SectorReader<File> {
    /// Opens the volume with this drive letter, for reading only. This needs admin rights.
    ///
    /// # Errors
    /// If `letter` is not A to Z, or if the volume cannot be opened or is not NTFS.
    pub fn open_drive(letter: char) -> Result<Self, Error> {
        if !letter.is_ascii_alphabetic() {
            return Err(io::Error::new(ErrorKind::InvalidInput, "not a drive letter").into());
        }
        // `File::open` asks for read access, and nothing else.
        Self::new(File::open(format!(r"\\.\{letter}:"))?)
    }
}

impl<S: Source> SectorReader<S> {
    /// Takes the sector size from the volume's boot sector.
    ///
    /// # Errors
    /// If the start of the volume cannot be read, or is not an NTFS boot sector.
    pub fn new(source: S) -> Result<Self, Error> {
        let mut reader = SectorReader {
            source,
            sector_size: LARGEST_SECTOR,
        };
        let mut start = [0; LARGEST_SECTOR];
        reader.read_at(0, &mut start)?;
        let sector_size = BootSector::parse(&start)?.sector_size;
        reader.sector_size = usize::try_from(sector_size).unwrap_or(LARGEST_SECTOR);
        Ok(reader)
    }
}

impl<S: Source> ReadAt for SectorReader<S> {
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        if buf.is_empty() {
            return Ok(());
        }
        let too_far = || io::Error::from(ErrorKind::UnexpectedEof);
        let before = usize::try_from(offset % self.sector_size as u64).map_err(|_| too_far())?;
        let start = offset - before as u64;
        let size = before
            .checked_add(buf.len())
            .and_then(|size| size.checked_next_multiple_of(self.sector_size))
            .ok_or_else(too_far)?;

        // Windows can also ask for the memory to start at a multiple of the sector size.
        let mut memory = vec![0; size.saturating_add(self.sector_size)];
        let skip = memory.as_ptr().align_offset(self.sector_size);
        let sectors = memory
            .get_mut(skip..)
            .and_then(|memory| memory.get_mut(..size))
            .ok_or_else(|| io::Error::from(ErrorKind::OutOfMemory))?;

        let mut done = 0;
        while let Some(rest) = sectors.get_mut(done..).filter(|rest| !rest.is_empty()) {
            let from = start.checked_add(done as u64).ok_or_else(too_far)?;
            match self.source.read_some(from, rest)? {
                0 => return Err(too_far()),
                got => done += got,
            }
        }
        let wanted = sectors
            .get(before..)
            .and_then(|sectors| sectors.get(..buf.len()))
            .ok_or_else(too_far)?;
        buf.copy_from_slice(wanted);
        Ok(())
    }
}
