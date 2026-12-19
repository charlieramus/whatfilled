use crate::Error;
use crate::bytes::{array_at, u16_at, u32_at, u64_at};

const HEADER_SIZE: usize = 48;
/// Fixups always work on 512-byte blocks, whatever the disk's sector size is.
const BLOCK_SIZE: usize = 512;

const IN_USE: u16 = 1;
const DIRECTORY: u16 = 2;

/// Points at a record in the Master File Table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileReference {
    /// The record number: 48 bits on disk.
    pub record: u64,
    /// Goes up each time the record is reused. If it differs from the record's own
    /// [`FileRecord::sequence`], this reference is out of date.
    pub sequence: u16,
}

impl FileReference {
    /// Splits the 8 bytes on disk: 48 bits of record number, then 16 bits of sequence.
    pub(crate) fn from_raw(raw: u64) -> FileReference {
        let [.., low, high] = raw.to_le_bytes();
        FileReference {
            record: raw & 0x0000_FFFF_FFFF_FFFF,
            sequence: u16::from_le_bytes([low, high]),
        }
    }
}

/// One file record, with its header read and its fixups undone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRecord {
    /// How many times this record has been reused.
    pub sequence: u16,
    /// Names the file has. Unlike Windows' own count, this includes short names.
    pub name_count: u16,
    /// False for a deleted file.
    pub in_use: bool,
    pub is_directory: bool,
    /// Where the first attribute starts, in bytes from the start of the record.
    pub first_attribute: u16,
    /// How many bytes of the record are in use. Anything after that is left over.
    pub used_size: u32,
    /// Set if this record only continues another one that ran out of space.
    pub base: Option<FileReference>,
    /// The whole record, with the original bytes put back at the end of every block.
    pub bytes: Vec<u8>,
}

impl FileRecord {
    /// Reads one record. `raw` must be exactly one record, as it is on disk.
    ///
    /// A deleted file's record is not an error: it is returned with `in_use` set to false.
    ///
    /// # Errors
    /// Checked in this order:
    /// 1. [`Error::Truncated`] if `raw` is shorter than the 48-byte header.
    /// 2. [`Error::BadSignature`] if it does not start with `FILE`.
    /// 3. [`Error::Truncated`] if the header gives a record size larger than `raw`.
    /// 4. [`Error::BadRecord`] if that size is smaller than `raw`, if the update sequence
    ///    array is outside the record or does not have one entry per 512-byte block plus one,
    ///    if the used size is larger than the record, or if the first attribute starts after
    ///    the used part.
    /// 5. [`Error::TornRecord`] for the first block whose fixup does not match.
    pub fn parse(raw: &[u8]) -> Result<FileRecord, Error> {
        if raw.len() < HEADER_SIZE {
            return Err(Error::Truncated {
                needed: HEADER_SIZE,
                got: raw.len(),
            });
        }
        let signature = array_at(raw, 0)?;
        if &signature != b"FILE" {
            return Err(Error::BadSignature(signature));
        }

        let used_size = u32_at(raw, 24)?;
        let record_size = to_usize(u32_at(raw, 28)?);
        if record_size > raw.len() {
            return Err(Error::Truncated {
                needed: record_size,
                got: raw.len(),
            });
        }
        if record_size < raw.len() {
            return Err(Error::BadRecord("record size"));
        }
        if to_usize(used_size) > record_size {
            return Err(Error::BadRecord("used size"));
        }
        let first_attribute = u16_at(raw, 20)?;
        if u32::from(first_attribute) > used_size {
            return Err(Error::BadRecord("first attribute"));
        }

        let bytes = undo_fixups(raw)?;
        let flags = u16_at(raw, 22)?;
        let base = u64_at(raw, 32)?;
        Ok(FileRecord {
            sequence: u16_at(raw, 16)?,
            name_count: u16_at(raw, 18)?,
            in_use: flags & IN_USE != 0,
            is_directory: flags & DIRECTORY != 0,
            first_attribute,
            used_size,
            base: (base != 0).then(|| FileReference::from_raw(base)),
            bytes,
        })
    }
}

/// Checks that every block was written, and puts back the bytes that the check replaced.
fn undo_fixups(raw: &[u8]) -> Result<Vec<u8>, Error> {
    let array_start = usize::from(u16_at(raw, 4)?);
    let entries = usize::from(u16_at(raw, 6)?);
    let array = raw
        .get(array_start..array_start + entries * 2)
        .ok_or(Error::BadRecord("fixup array position"))?;
    let (array, _) = array.as_chunks::<2>();
    let Some((number, saved)) = array.split_first() else {
        return Err(Error::BadRecord("fixup count"));
    };

    let mut bytes = raw.to_vec();
    let (blocks, rest) = bytes.as_chunks_mut::<BLOCK_SIZE>();
    if blocks.len() != saved.len() || !rest.is_empty() {
        return Err(Error::BadRecord("fixup count"));
    }
    for (block, (content, original)) in blocks.iter_mut().zip(saved).enumerate() {
        let [.., a, b] = content;
        if [*a, *b] != *number {
            return Err(Error::TornRecord { block });
        }
        [*a, *b] = *original;
    }
    Ok(bytes)
}

/// Lossless on every target we build for. On a 16-bit one it would give a size that is
/// refused, not a wrong one.
fn to_usize(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}
