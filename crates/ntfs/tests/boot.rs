//! Stage 3: the boot sector.

mod common;

use common::Fixture;
use whatfilled_made_up::build::{boot_sector, put};
use whatfilled_ntfs::{BootSector, Error, ReadAt};

fn bad_value(bytes: &[u8]) -> bool {
    matches!(BootSector::parse(bytes), Err(Error::BadBootSector(_)))
}

#[test]
fn reads_the_fixture() {
    let image = Fixture::load("basic").image;
    let boot = BootSector::parse(&image).unwrap();
    assert_eq!(boot.sector_size, 512);
    assert_eq!(boot.cluster_size, 4096);
    assert_eq!(boot.record_size, 1024);
    // The stored count leaves out the last sector, which holds the copy.
    assert_eq!((boot.total_sectors + 1) * 512, image.len() as u64);

    // The first record of the MFT describes the MFT itself.
    let mut signature = [0; 4];
    image
        .read_at(boot.mft_offset().unwrap(), &mut signature)
        .unwrap();
    assert_eq!(&signature, b"FILE");
}

#[test]
fn record_size_as_a_power_of_two() {
    // A negative number -n means 2 to the power n bytes.
    let mut b = boot_sector();
    assert_eq!(BootSector::parse(&b).unwrap().record_size, 1024);
    b[64] = (-12i8) as u8;
    assert_eq!(BootSector::parse(&b).unwrap().record_size, 4096);
}

#[test]
fn record_size_in_clusters() {
    // A positive number counts clusters. Here a cluster is one 512-byte sector.
    let mut b = boot_sector();
    b[13] = 1;
    b[64] = 2;
    assert_eq!(BootSector::parse(&b).unwrap().record_size, 1024);
}

#[test]
fn records_can_be_smaller_than_a_sector() {
    // Windows makes volumes with 4096-byte sectors and 1024-byte records.
    let mut b = boot_sector();
    put(&mut b, 11, &4096u16.to_le_bytes());
    b[13] = 1;
    let boot = BootSector::parse(&b).unwrap();
    assert_eq!((boot.sector_size, boot.record_size), (4096, 1024));
}

#[test]
fn record_size_must_make_sense() {
    // Zero; 2^1, 2^63 and 2^128 bytes; 3 clusters (not a power of two); 127 clusters.
    for value in [0, -1, -63, -128, 3, 127i8] {
        let mut b = boot_sector();
        b[64] = value as u8;
        assert!(bad_value(&b), "accepted {value}");
    }
}

#[test]
fn cluster_size_in_sectors_or_as_a_power_of_two() {
    // Up to 128 it counts sectors. Above that it is a negative power, as for records.
    for (value, size) in [(1, 512), (8, 4096), (128, 65_536), (0xF8, 131_072)] {
        let mut b = boot_sector();
        b[13] = value;
        assert_eq!(BootSector::parse(&b).unwrap().cluster_size, size);
    }
}

#[test]
fn cluster_size_must_make_sense() {
    // Zero; 3 sectors; 2^127 and 2^13 sectors (4 MB).
    for value in [0, 3, 0x81, 0xF3] {
        let mut b = boot_sector();
        b[13] = value;
        assert!(bad_value(&b), "accepted {value:#x}");
    }
}

#[test]
fn sector_size_must_make_sense() {
    for value in [0u16, 1, 256, 513, 8192] {
        let mut b = boot_sector();
        put(&mut b, 11, &value.to_le_bytes());
        assert!(bad_value(&b), "accepted {value}");
    }
}

#[test]
fn other_file_systems_are_refused() {
    let mut b = boot_sector();
    put(&mut b, 3, b"EXFAT   ");
    assert!(matches!(BootSector::parse(&b), Err(Error::NotNtfs)));

    let mut b = boot_sector();
    b[511] = 0;
    assert!(matches!(BootSector::parse(&b), Err(Error::NotNtfs)));
}

#[test]
fn cut_short() {
    let b = boot_sector();
    for length in 0..512 {
        assert!(
            matches!(
                BootSector::parse(&b[..length]),
                Err(Error::Truncated { needed: 512, got }) if got == length
            ),
            "length {length}"
        );
    }
}

#[test]
fn mft_offset_does_not_overflow() {
    let mut b = boot_sector();
    let boot = BootSector::parse(&b).unwrap();
    assert_eq!(boot.mft_offset().unwrap(), 786_432 * 4096);

    put(&mut b, 48, &u64::MAX.to_le_bytes());
    // Refusing it in parse() would be fine too.
    let result = BootSector::parse(&b).and_then(|boot| boot.mft_offset());
    assert!(matches!(result, Err(Error::BadBootSector(_))));
}
