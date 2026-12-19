//! Builds NTFS structures by hand, for cases that Windows will not produce on request.

pub const RECORD_SIZE: usize = 1024;
/// Where `file_record` puts the update sequence array, and the first attribute after it.
pub const FIXUP_ARRAY: usize = 48;
pub const FIRST_ATTRIBUTE: usize = 56;

pub fn put(bytes: &mut [u8], at: usize, value: &[u8]) {
    bytes[at..at + value.len()].copy_from_slice(value);
}

/// The boot sector of a volume with 512-byte sectors, 4 KB clusters and 1 KB records.
pub fn boot_sector() -> Vec<u8> {
    let mut b = vec![0; 512];
    put(&mut b, 3, b"NTFS    ");
    put(&mut b, 11, &512u16.to_le_bytes()); // bytes per sector
    b[13] = 8; // sectors per cluster
    put(&mut b, 40, &999_999u64.to_le_bytes()); // total sectors
    put(&mut b, 48, &786_432u64.to_le_bytes()); // cluster of the MFT
    put(&mut b, 56, &2u64.to_le_bytes()); // cluster of the MFT's partial copy
    b[64] = (-10i8) as u8; // record size: 2 to the power 10
    b[68] = 1; // index block size: 1 cluster
    put(&mut b, 510, &[0x55, 0xAA]);
    b
}

/// A record in use, with no attributes, as it looks before fixups are applied. Bytes after
/// the used part are filled with a pattern, so that a wrong fixup shows up.
pub fn file_record() -> Vec<u8> {
    let mut r: Vec<u8> = (0..RECORD_SIZE).map(|i| (i % 251) as u8).collect();
    r[..64].fill(0);
    put(&mut r, 0, b"FILE");
    put(&mut r, 4, &(FIXUP_ARRAY as u16).to_le_bytes());
    put(&mut r, 6, &3u16.to_le_bytes()); // the number, plus one entry for each of 2 blocks
    put(&mut r, 16, &5u16.to_le_bytes()); // sequence
    put(&mut r, 18, &1u16.to_le_bytes()); // names
    put(&mut r, 20, &(FIRST_ATTRIBUTE as u16).to_le_bytes());
    put(&mut r, 22, &1u16.to_le_bytes()); // flags: in use
    put(&mut r, 24, &64u32.to_le_bytes()); // used size
    put(&mut r, 28, &(RECORD_SIZE as u32).to_le_bytes());
    put(&mut r, FIRST_ATTRIBUTE, &[0xFF; 4]); // end of attributes
    r
}

/// Does what NTFS does just before it writes a record: saves the last two bytes of every
/// 512-byte block in the array, and puts the update sequence number in their place.
pub fn apply_fixups(record: &mut [u8], number: u16) {
    put(record, FIXUP_ARRAY, &number.to_le_bytes());
    for block in 0..record.len() / 512 {
        let end = block * 512 + 510;
        let saved = [record[end], record[end + 1]];
        put(record, FIXUP_ARRAY + 2 + block * 2, &saved);
        put(record, end, &number.to_le_bytes());
    }
}
