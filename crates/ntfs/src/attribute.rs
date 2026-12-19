use crate::bytes::{u8_at, u16_at, u32_at, u64_at, utf16_at};
use crate::runs::{Run, parse_runs};
use crate::{Error, FileRecord};

const END: u32 = 0xFFFF_FFFF;

/// One piece of information in a file record: the dates, a name, the data, and so on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute<'a> {
    /// What it holds: one of the constants below, or a kind that this parser does not use.
    pub kind: u32,
    /// Tells apart attributes of the same kind in one record.
    pub id: u16,
    /// Empty for most attributes. For [`Attribute::DATA`] it is the stream's name.
    pub name: String,
    pub content: Content<'a>,
}

/// Where the contents of an attribute are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content<'a> {
    /// Small enough to be stored in the record itself.
    Resident(&'a [u8]),
    /// Stored elsewhere on the volume.
    NonResident(Extent),
}

/// Where an attribute's clusters are. A very fragmented file has several of these, each in
/// its own record and covering the next part of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extent {
    /// Position of this part in the file, in clusters. 0 for the first part.
    pub first_cluster: u64,
    pub runs: Vec<Run>,
    /// Logical size of the whole attribute in bytes. Only the first part holds it.
    pub size: u64,
}

impl Attribute<'_> {
    pub const STANDARD_INFORMATION: u32 = 0x10;
    pub const ATTRIBUTE_LIST: u32 = 0x20;
    pub const FILE_NAME: u32 = 0x30;
    pub const DATA: u32 = 0x80;
}

impl FileRecord {
    /// Goes through the attributes stored in this record. It stops after the first error,
    /// because there is no way to tell where the next attribute would start.
    pub fn attributes(&self) -> impl Iterator<Item = Result<Attribute<'_>, Error>> {
        let used = usize::try_from(self.used_size)
            .ok()
            .and_then(|size| self.bytes.get(..size))
            .unwrap_or_default();
        let mut at = Some(usize::from(self.first_attribute));
        std::iter::from_fn(move || {
            // `at` stays empty after an error or the end mark.
            let start = at.take()?;
            match next_attribute(used, start) {
                Ok(Some((attribute, next))) => {
                    at = Some(next);
                    Some(Ok(attribute))
                }
                Ok(None) => None,
                Err(e) => Some(Err(e)),
            }
        })
    }
}

/// Reads the attribute at `start`, and says where the next one is. `None` is the end mark.
fn next_attribute(used: &[u8], start: usize) -> Result<Option<(Attribute<'_>, usize)>, Error> {
    let bytes = used.get(start..).unwrap_or_default();
    let kind = u32_at(bytes, 0)?;
    if kind == END {
        return Ok(None);
    }
    let length = usize::try_from(u32_at(bytes, 4)?).unwrap_or(usize::MAX);
    // 24 bytes is the shortest header. This also rules out a length of 0, which would never
    // get to the end.
    let bytes = bytes
        .get(..length)
        .filter(|_| length >= 24)
        .ok_or(Error::BadRecord("attribute length"))?;

    let name_length = usize::from(u8_at(bytes, 9)?);
    let name = match name_length {
        0 => String::new(),
        _ => utf16_at(bytes, usize::from(u16_at(bytes, 10)?), name_length)?,
    };
    let content = match u8_at(bytes, 8)? {
        0 => Content::Resident(resident_value(bytes)?),
        _ => Content::NonResident(parse_extent(bytes)?),
    };
    let attribute = Attribute {
        kind,
        id: u16_at(bytes, 14)?,
        name,
        content,
    };
    Ok(Some((attribute, start + length)))
}

fn resident_value(bytes: &[u8]) -> Result<&[u8], Error> {
    let length = usize::try_from(u32_at(bytes, 16)?).unwrap_or(usize::MAX);
    bytes
        .get(usize::from(u16_at(bytes, 20)?)..)
        .and_then(|rest| rest.get(..length))
        .ok_or(Error::BadRecord("attribute value"))
}

fn parse_extent(bytes: &[u8]) -> Result<Extent, Error> {
    let first_cluster = u64_at(bytes, 16)?;
    let last_cluster = u64_at(bytes, 24)?;
    let runs = bytes
        .get(usize::from(u16_at(bytes, 32)?)..)
        .ok_or(Error::BadRecord("run list position"))
        .and_then(parse_runs)?;

    // With no clusters at all, the last one is stored as -1.
    let expected = last_cluster.wrapping_add(1).checked_sub(first_cluster);
    let total = runs
        .iter()
        .try_fold(0u64, |sum, run| sum.checked_add(run.clusters));
    if total.is_none() || total != expected {
        return Err(Error::BadRecord("run list length"));
    }
    Ok(Extent {
        first_cluster,
        runs,
        size: u64_at(bytes, 48)?,
    })
}
