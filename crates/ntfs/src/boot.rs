use crate::Error;
use crate::bytes::{u8_at, u16_at, u64_at};

const BOOT_SECTOR_SIZE: usize = 512;
const MAX_CLUSTER_SIZE: u32 = 2 * 1024 * 1024;
/// A record is made of 512-byte blocks, whatever the sector size is.
const MIN_RECORD_SIZE: u32 = 512;
const MAX_RECORD_SIZE: u32 = 64 * 1024;

/// What the boot sector says about the volume. Everything else is found from here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootSector {
    /// Bytes in one sector.
    pub sector_size: u32,
    /// Bytes in one cluster, the unit that disk space is handed out in.
    pub cluster_size: u32,
    /// Sectors in the volume, as stored. It leaves out the last sector, which holds a copy of
    /// the boot sector.
    pub total_sectors: u64,
    /// The cluster where the Master File Table starts.
    pub mft_cluster: u64,
    /// Bytes in one file record.
    pub record_size: u32,
}

impl BootSector {
    /// Reads a boot sector from the first 512 bytes of a volume. Extra bytes are ignored.
    ///
    /// # Errors
    /// - [`Error::Truncated`] if there are fewer than 512 bytes.
    /// - [`Error::NotNtfs`] if the `NTFS` name or the `55 AA` end mark is missing.
    /// - [`Error::BadBootSector`] if
    ///   - the sector size is not 512, 1024, 2048 or 4096,
    ///   - the cluster size is zero, not a power of two, or above 2 MB, or
    ///   - the record size is not a power of two from 512 bytes to 64 KB. It can be smaller
    ///     than a sector.
    pub fn parse(bytes: &[u8]) -> Result<BootSector, Error> {
        let bytes = bytes.get(..BOOT_SECTOR_SIZE).ok_or(Error::Truncated {
            needed: BOOT_SECTOR_SIZE,
            got: bytes.len(),
        })?;
        if bytes.get(3..11) != Some(b"NTFS    ".as_slice())
            || bytes.get(510..512) != Some([0x55, 0xAA].as_slice())
        {
            return Err(Error::NotNtfs);
        }

        let sector_size = u32::from(u16_at(bytes, 11)?);
        if !matches!(sector_size, 512 | 1024 | 2048 | 4096) {
            return Err(Error::BadBootSector("sector size"));
        }

        // Up to 128 this counts sectors. Above that it is a negative power of two.
        let sectors_per_cluster = match u8_at(bytes, 13)? {
            count @ 0..=128 => Some(u32::from(count)),
            power => power_of_two(power.cast_signed()),
        };
        let cluster_size = sectors_per_cluster
            .and_then(|count| count.checked_mul(sector_size))
            .filter(|size| size.is_power_of_two() && *size <= MAX_CLUSTER_SIZE)
            .ok_or(Error::BadBootSector("cluster size"))?;

        // A positive number counts clusters. A negative one is a power of two, in bytes.
        let record_size = match u8_at(bytes, 64)?.cast_signed() {
            count @ 0.. => u32::from(count.unsigned_abs()).checked_mul(cluster_size),
            power => power_of_two(power),
        }
        .filter(|size| size.is_power_of_two() && (MIN_RECORD_SIZE..=MAX_RECORD_SIZE).contains(size))
        .ok_or(Error::BadBootSector("record size"))?;

        Ok(BootSector {
            sector_size,
            cluster_size,
            total_sectors: u64_at(bytes, 40)?,
            mft_cluster: u64_at(bytes, 48)?,
            record_size,
        })
    }

    /// Where the Master File Table starts, in bytes from the start of the volume.
    ///
    /// # Errors
    /// [`Error::BadBootSector`] if the result does not fit in a `u64`.
    pub fn mft_offset(&self) -> Result<u64, Error> {
        self.mft_cluster
            .checked_mul(u64::from(self.cluster_size))
            .ok_or(Error::BadBootSector("MFT cluster"))
    }

    /// `record_size`, for making a buffer. `parse` keeps it at 64 KB or less.
    pub(crate) fn record_size_in_memory(&self) -> usize {
        usize::try_from(self.record_size).unwrap_or(0)
    }
}

/// 2 to the power -`negative`, or `None` if that does not fit.
fn power_of_two(negative: i8) -> Option<u32> {
    1u32.checked_shl(u32::from(negative.unsigned_abs()))
}
