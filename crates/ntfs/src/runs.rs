use crate::Error;

/// Neighbouring clusters of a file that are also neighbours on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    /// Where it starts on the volume, in clusters. `None` is a gap: that part of a sparse or
    /// compressed file takes no space.
    pub start: Option<u64>,
    /// How many clusters long it is. Never 0.
    pub clusters: u64,
}

/// Reads a run list, up to its end mark.
///
/// Each run is a byte that gives the size of the two numbers after it: the length, and the
/// distance from the start of the previous run. The distance can be negative.
///
/// # Errors
/// [`Error::BadRecord`] if the list has no end mark, a run has no length, a number takes more
/// than 8 bytes, or a run starts before the volume does.
pub fn parse_runs(bytes: &[u8]) -> Result<Vec<Run>, Error> {
    let bad = Error::BadRecord;
    let mut runs = Vec::new();
    let mut previous = 0i64;
    let mut rest = bytes;
    loop {
        let (&sizes, after) = rest.split_first().ok_or(bad("run list has no end"))?;
        if sizes == 0 {
            return Ok(runs);
        }
        let (length, after) = after
            .split_at_checked(usize::from(sizes & 0x0F))
            .ok_or(bad("run length"))?;
        let (distance, after) = after
            .split_at_checked(usize::from(sizes >> 4))
            .ok_or(bad("run start"))?;

        let clusters = signed(length)
            .and_then(|n| u64::try_from(n).ok())
            .filter(|&n| n > 0)
            .ok_or(bad("run length"))?;
        let start = if distance.is_empty() {
            None // A gap. The next distance still counts from the last real run.
        } else {
            previous = signed(distance)
                .and_then(|n| previous.checked_add(n))
                .ok_or(bad("run start"))?;
            Some(u64::try_from(previous).map_err(|_| bad("run start"))?)
        };
        runs.push(Run { start, clusters });
        rest = after;
    }
}

/// A little-endian number of 1 to 8 bytes, whose top bit is the sign.
fn signed(bytes: &[u8]) -> Option<i64> {
    let negative = bytes.last()? & 0x80 != 0;
    let mut full = [if negative { 0xFF } else { 0 }; 8];
    full.get_mut(..bytes.len())?.copy_from_slice(bytes);
    Some(i64::from_le_bytes(full))
}
