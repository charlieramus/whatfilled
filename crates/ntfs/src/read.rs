use std::io;

/// Something that can hand over bytes from a given place: a test image, a live drive, or a
/// file in a browser. Offset 0 is the first byte of the NTFS volume, not of the whole disk.
pub trait ReadAt {
    /// Fills all of `buf` with the bytes that start at `offset`, or returns an error.
    ///
    /// Reading past the end must give [`io::ErrorKind::UnexpectedEof`]. That is how a volume
    /// that claims to be larger than it is gets noticed.
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()>;
}

/// An image that is already in memory.
impl ReadAt for [u8] {
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        let source = usize::try_from(offset)
            .ok()
            .and_then(|start| self.get(start..start.checked_add(buf.len())?))
            .ok_or(io::ErrorKind::UnexpectedEof)?;
        buf.copy_from_slice(source);
        Ok(())
    }
}

impl<R: ReadAt + ?Sized> ReadAt for &R {
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        (**self).read_at(offset, buf)
    }
}
