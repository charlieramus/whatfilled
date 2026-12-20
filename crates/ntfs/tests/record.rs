//! Stage 3: a single file record.

mod common;

use common::Fixture;
use whatfilled_made_up::build::{FIXUP_ARRAY, RECORD_SIZE, apply_fixups, file_record, put};
use whatfilled_ntfs::{Error, FileRecord, FileReference};

/// Where record 0 is in the fixture. Written out, so that these tests do not need boot.rs.
const FIXTURE_MFT: usize = 2640 * 4096;

fn fixture_record(image: &[u8], number: u64) -> &[u8] {
    let start = FIXTURE_MFT + number as usize * RECORD_SIZE;
    &image[start..start + RECORD_SIZE]
}

/// Changes a good record before its fixups are applied, then reads it.
fn parse_with(change: impl Fn(&mut Vec<u8>)) -> Result<FileRecord, Error> {
    let mut r = file_record();
    change(&mut r);
    apply_fixups(&mut r, 0x0207);
    FileRecord::parse(&r)
}

#[test]
fn reads_the_header_and_undoes_the_fixups() {
    let original = file_record();
    let record = parse_with(|_| {}).unwrap();
    assert_eq!(record.sequence, 5);
    assert_eq!(record.name_count, 1);
    assert!(record.in_use);
    assert!(!record.is_directory);
    assert_eq!(record.first_attribute, 56);
    assert_eq!(record.used_size, 64);
    assert_eq!(record.base, None);

    assert_eq!(record.bytes.len(), RECORD_SIZE);
    assert_eq!(record.bytes[510..512], original[510..512]);
    assert_eq!(record.bytes[1022..], original[1022..]);
    // Everything after the fixup array is back to what it was.
    assert_eq!(record.bytes[56..], original[56..]);
}

#[test]
fn reads_every_file_and_folder_in_the_fixture() {
    let fixture = Fixture::load("basic");
    for row in &fixture.rows {
        let Some(number) = row.record else { continue };
        let record = FileRecord::parse(fixture_record(&fixture.image, number)).unwrap();
        assert!(record.in_use, "{}", row.path);
        assert_eq!(record.is_directory, row.kind == "dir", "{}", row.path);
        assert_eq!(record.base, None, "{}", row.path);
        // NTFS also counts the short name, which Windows' own number leaves out.
        assert!(
            u64::from(record.name_count) >= row.names.unwrap(),
            "{}",
            row.path
        );
    }
}

#[test]
fn flags() {
    for (flags, in_use, is_directory) in [(0u16, false, false), (1, true, false), (3, true, true)] {
        let record = parse_with(|r| put(r, 22, &flags.to_le_bytes())).unwrap();
        assert_eq!(
            (record.in_use, record.is_directory),
            (in_use, is_directory),
            "flags {flags}"
        );
    }
}

#[test]
fn a_continuation_names_its_base_record() {
    // 48 bits of record number, then 16 bits of sequence.
    let reference = (9u64 << 48) | 0x0001_0000_002A;
    let record = parse_with(|r| put(r, 32, &reference.to_le_bytes())).unwrap();
    assert_eq!(
        record.base,
        Some(FileReference {
            record: 0x0001_0000_002A,
            sequence: 9
        })
    );
}

#[test]
fn a_4_kb_record_has_eight_blocks() {
    // Blocks are 512 bytes even when the disk's sectors are 4096 bytes.
    let mut r = file_record();
    r.resize(4096, 0xAB);
    put(&mut r, 6, &9u16.to_le_bytes());
    put(&mut r, 20, &72u16.to_le_bytes());
    put(&mut r, 24, &80u32.to_le_bytes());
    put(&mut r, 28, &4096u32.to_le_bytes());
    let original = r.clone();
    apply_fixups(&mut r, 0x0207);
    let record = FileRecord::parse(&r).unwrap();
    assert_eq!(record.bytes[72..], original[72..]);
}

#[test]
fn a_torn_record_is_refused() {
    for block in 0..2 {
        let mut r = file_record();
        apply_fixups(&mut r, 0x0207);
        r[block * 512 + 510] ^= 1;
        assert!(
            matches!(FileRecord::parse(&r), Err(Error::TornRecord { block: b }) if b == block),
            "block {block}"
        );
    }
}

#[test]
fn a_wrong_signature_is_refused() {
    // BAAD is written by Windows' disk check. Zeros are a record that was never used.
    for signature in [*b"BAAD", [0; 4], *b"INDX"] {
        let result = parse_with(|r| put(r, 0, &signature));
        assert!(matches!(result, Err(Error::BadSignature(found)) if found == signature));
    }
}

#[test]
fn cut_short() {
    let mut r = file_record();
    apply_fixups(&mut r, 0x0207);
    for length in 0..RECORD_SIZE {
        assert!(
            matches!(
                FileRecord::parse(&r[..length]),
                Err(Error::Truncated { got, .. }) if got == length
            ),
            "length {length}"
        );
    }
}

#[test]
fn header_values_must_make_sense() {
    type Change = fn(&mut Vec<u8>);
    // These are changed after the fixups are applied, so that only the header is wrong.
    let cases: [(&str, Change); 8] = [
        ("record size smaller than given", |r| {
            put(r, 28, &512u32.to_le_bytes())
        }),
        ("record size zero", |r| put(r, 28, &0u32.to_le_bytes())),
        ("fixup array outside the record", |r| {
            put(r, 4, &1020u16.to_le_bytes())
        }),
        ("fixup array far outside", |r| {
            put(r, 4, &u16::MAX.to_le_bytes())
        }),
        ("too few fixups", |r| put(r, 6, &2u16.to_le_bytes())),
        ("no fixups", |r| put(r, 6, &0u16.to_le_bytes())),
        ("used size larger than the record", |r| {
            put(r, 24, &1025u32.to_le_bytes())
        }),
        ("first attribute after the used part", |r| {
            put(r, 20, &65u16.to_le_bytes())
        }),
    ];
    for (name, change) in cases {
        let mut r = file_record();
        apply_fixups(&mut r, 0x0207);
        change(&mut r);
        assert!(
            matches!(FileRecord::parse(&r), Err(Error::BadRecord(_))),
            "{name}"
        );
    }
}

#[test]
fn the_fixup_array_can_be_elsewhere() {
    // Older volumes put it at byte 42. Its place must be read, not assumed.
    let mut r = file_record();
    apply_fixups(&mut r, 0x0207);
    let array: Vec<u8> = r[FIXUP_ARRAY..FIXUP_ARRAY + 6].to_vec();
    put(&mut r, FIXUP_ARRAY, &[0; 6]);
    put(&mut r, 42, &array);
    put(&mut r, 4, &42u16.to_le_bytes());
    let record = FileRecord::parse(&r).unwrap();
    assert_eq!(record.bytes[510..512], file_record()[510..512]);
}
