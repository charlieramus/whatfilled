//! Reads of any size, from a volume that only hands out whole sectors.

#[allow(dead_code)]
#[path = "../../ntfs/tests/common/build.rs"]
mod build;

use build::*;
use std::io::{self, ErrorKind};
use whatfilled_helper::{SectorReader, Source};
use whatfilled_ntfs::{Error, ReadAt, Volume};

/// Refuses what Windows refuses on a raw volume. The first read may ask for 4096 bytes at 0,
/// before the reader knows the sector size.
struct FakeVolume {
    bytes: Vec<u8>,
    sector: usize,
    /// The most that one read returns.
    at_once: usize,
}

impl Source for FakeVolume {
    fn read_some(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        let address = buf.as_ptr() as usize;
        for value in [offset as usize, buf.len(), address] {
            if !value.is_multiple_of(self.sector) {
                return Err(io::Error::from_raw_os_error(87)); // "The parameter is incorrect"
            }
        }
        let rest = self.bytes.get(offset as usize..).unwrap_or_default();
        let size = rest.len().min(buf.len()).min(self.at_once);
        buf[..size].copy_from_slice(&rest[..size]);
        Ok(size)
    }
}

const SECTORS: usize = 16;

/// A volume of 16 sectors, where every byte after the boot sector depends on its position.
fn volume(sector: usize, at_once: usize) -> (Vec<u8>, SectorReader<FakeVolume>) {
    let mut bytes: Vec<u8> = (0..sector * SECTORS).map(|i| (i % 251) as u8).collect();
    let mut boot = boot_sector();
    put(&mut boot, 11, &(sector as u16).to_le_bytes());
    boot[13] = (4096 / sector) as u8;
    boot[64] = (-12i8) as u8; // records of 4096 bytes, which are allowed with both sizes
    put(&mut bytes, 0, &boot);
    let fake = FakeVolume {
        bytes: bytes.clone(),
        sector,
        at_once,
    };
    (bytes, SectorReader::new(fake).unwrap())
}

#[test]
fn any_range_gives_the_right_bytes() {
    for sector in [512, 4096] {
        let end = sector * SECTORS;
        let ranges = [
            ("a whole sector", sector, sector),
            ("inside one sector", sector + 10, 100),
            ("one byte", 3 * sector - 1, 1),
            ("across two sectors", 2 * sector - 1, 2),
            ("across many sectors", sector + 7, 5 * sector),
            ("the last byte", end - 1, 1),
            ("the last sector", end - sector, sector),
            (
                "from a sector's middle to the end",
                end - sector - 9,
                sector + 9,
            ),
            ("everything", 0, end),
            ("nothing", 5, 0),
            ("nothing, past the end", end + 5, 0),
        ];
        // Also from a source that returns one sector at a time.
        for at_once in [usize::MAX, sector] {
            let (bytes, reader) = volume(sector, at_once);
            for (case, start, size) in ranges {
                let mut found = vec![0xEE; size];
                let result = reader.read_at(start as u64, &mut found);
                assert!(result.is_ok(), "{case}, {sector}: {result:?}");
                let expected = bytes.get(start..start + size).unwrap_or_default();
                assert_eq!(found, expected, "{case}, {sector}");
            }
        }
    }
}

#[test]
fn past_the_end_is_unexpected_eof() {
    for sector in [512, 4096] {
        let end = (sector * SECTORS) as u64;
        let (_, reader) = volume(sector, usize::MAX);
        let ranges = [
            ("one byte too many", end - 10, 11),
            ("a sector too many", end - sector as u64, 2 * sector),
            ("starts at the end", end, 1),
            ("starts after the end", end + 1000, 512),
            ("the last possible position", u64::MAX, 1),
            ("goes past the last possible position", u64::MAX - 5, 4096),
        ];
        for (case, start, size) in ranges {
            let error = reader.read_at(start, &mut vec![0; size]).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::UnexpectedEof, "{case}, {sector}");
        }
    }
}

#[test]
fn the_list_is_the_same_as_without_sectors() {
    let file = |name: &str| {
        let name = file_name(1, reference(5, 5), 3, name, 3);
        record_with(&[dates(1, 2), name, resident(DATA, 2, "", b"abc")], 1, 0)
    };
    let mut image = image(&[(30, file("one")), (31, file("two")), (63, file("last"))]);
    let expected = Volume::open(image.as_slice()).unwrap().list();
    for sector in [512, 4096] {
        // The same volume, described in larger sectors. Its records stay 1024 bytes.
        put(&mut image, 11, &(sector as u16).to_le_bytes());
        image[13] = (4096 / sector) as u8;
        put(
            &mut image,
            40,
            &(VOLUME_CLUSTERS * 4096 / sector as u64).to_le_bytes(),
        );
        let fake = FakeVolume {
            bytes: image.clone(),
            sector,
            at_once: usize::MAX,
        };
        let found = Volume::open(SectorReader::new(fake).unwrap())
            .unwrap()
            .list();
        assert!(found.unreadable.is_empty());
        assert_eq!(found.entries.len(), 4); // with $MFT
        assert_eq!(found.entries, expected.entries);
    }
}

#[test]
fn a_volume_that_claims_to_be_larger_than_it_is() {
    // The table should end at cluster 20, and the image ends before that.
    let mut bytes = image(&[]);
    bytes.truncate(19 * 4096);
    let fake = FakeVolume {
        bytes,
        sector: 512,
        at_once: usize::MAX,
    };
    let result = Volume::open(SectorReader::new(fake).unwrap());
    let Some(Error::BadRecord(reason)) = result.err() else {
        panic!("not noticed");
    };
    assert_eq!(reason, "the MFT goes past the end of the volume");
}

#[test]
fn refuses_what_is_not_ntfs_or_not_a_drive() {
    let fake = FakeVolume {
        bytes: vec![0; 8192],
        sector: 512,
        at_once: usize::MAX,
    };
    assert!(matches!(
        SectorReader::new(fake).err(),
        Some(Error::NotNtfs)
    ));
    for letter in ['1', '\\', 'é', ' '] {
        let error = SectorReader::open_drive(letter).err();
        assert!(matches!(error, Some(Error::Io(e)) if e.kind() == ErrorKind::InvalidInput));
    }
}
