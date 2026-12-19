//! The contents of the attributes that hold dates, names and the attribute list.
//!
//! Dates are Windows FILETIMEs: 100 ns units since 1601-01-01 UTC.

use crate::bytes::{u8_at, u16_at, u32_at, u64_at, utf16_at};
use crate::{Error, FileReference};

/// `$STANDARD_INFORMATION`: the dates that Windows shows, which programs can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StandardInfo {
    pub created: u64,
    pub modified: u64,
    /// Windows file attributes, such as hidden (2), sparse (0x200) or compressed (0x800).
    pub flags: u32,
}

impl StandardInfo {
    /// # Errors
    /// [`Error::Truncated`] if the value is too short.
    pub fn parse(value: &[u8]) -> Result<StandardInfo, Error> {
        Ok(StandardInfo {
            created: u64_at(value, 0)?,
            modified: u64_at(value, 8)?,
            flags: u32_at(value, 32)?,
        })
    }
}

/// `$FILE_NAME`: one name of a file, and the folder it is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileName {
    pub parent: FileReference,
    /// The creation date when this name was made. Programs cannot change it directly, but a
    /// rename or move copies the other date over it.
    pub created: u64,
    /// Windows allows names that are not valid Unicode. Their bad parts become U+FFFD.
    pub name: String,
    /// True for a short name, such as `LONGNA~1.TXT`, made to go with a long one.
    pub is_short: bool,
}

impl FileName {
    /// # Errors
    /// [`Error::Truncated`] if the value is too short, or [`Error::BadRecord`] if the name is
    /// empty.
    pub fn parse(value: &[u8]) -> Result<FileName, Error> {
        let length = usize::from(u8_at(value, 64)?);
        if length == 0 {
            return Err(Error::BadRecord("empty file name"));
        }
        Ok(FileName {
            parent: FileReference::from_raw(u64_at(value, 0)?),
            created: u64_at(value, 8)?,
            name: utf16_at(value, 66, length)?,
            // 0 = case-sensitive, 1 = long, 2 = short, 3 = one name that serves as both.
            is_short: u8_at(value, 65)? == 2,
        })
    }
}

/// One line of an `$ATTRIBUTE_LIST`: which record holds which attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ListEntry {
    pub kind: u32,
    pub id: u16,
    pub record: FileReference,
}

/// Goes through the lines of an attribute list, and stops after the first error.
pub(crate) fn attribute_list(value: &[u8]) -> impl Iterator<Item = Result<ListEntry, Error>> {
    let mut rest = value;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        match next_list_entry(rest) {
            Ok((entry, after)) => {
                rest = after;
                Some(Ok(entry))
            }
            Err(e) => {
                rest = &[];
                Some(Err(e))
            }
        }
    })
}

fn next_list_entry(bytes: &[u8]) -> Result<(ListEntry, &[u8]), Error> {
    let entry = ListEntry {
        kind: u32_at(bytes, 0)?,
        id: u16_at(bytes, 24)?,
        record: FileReference::from_raw(u64_at(bytes, 16)?),
    };
    let length = usize::from(u16_at(bytes, 4)?);
    // 26 bytes are read above, and a shorter length would read some of them again.
    let after = bytes
        .get(length..)
        .filter(|_| length >= 26)
        .ok_or(Error::BadRecord("attribute list entry length"))?;
    Ok((entry, after))
}
