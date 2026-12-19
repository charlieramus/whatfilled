//! Reading little-endian numbers out of untrusted bytes, without ever going out of range.

use crate::Error;

/// Copies `N` bytes that start at `at`.
pub(crate) fn array_at<const N: usize>(bytes: &[u8], at: usize) -> Result<[u8; N], Error> {
    let needed = at.saturating_add(N);
    bytes
        .get(at..needed)
        .and_then(|found| found.try_into().ok())
        .ok_or(Error::Truncated {
            needed,
            got: bytes.len(),
        })
}

pub(crate) fn u8_at(bytes: &[u8], at: usize) -> Result<u8, Error> {
    array_at(bytes, at).map(u8::from_le_bytes)
}

pub(crate) fn u16_at(bytes: &[u8], at: usize) -> Result<u16, Error> {
    array_at(bytes, at).map(u16::from_le_bytes)
}

pub(crate) fn u32_at(bytes: &[u8], at: usize) -> Result<u32, Error> {
    array_at(bytes, at).map(u32::from_le_bytes)
}

pub(crate) fn u64_at(bytes: &[u8], at: usize) -> Result<u64, Error> {
    array_at(bytes, at).map(u64::from_le_bytes)
}
