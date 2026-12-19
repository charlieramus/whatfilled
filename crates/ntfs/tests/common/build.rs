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

// ---- Attributes ---------------------------------------------------------------------------

pub const STANDARD_INFORMATION: u32 = 0x10;
pub const ATTRIBUTE_LIST: u32 = 0x20;
pub const FILE_NAME: u32 = 0x30;
pub const DATA: u32 = 0x80;

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// Starts an attribute: a header of `header` bytes, the name, then `rest`.
fn attribute(kind: u32, id: u16, name: &str, header: usize, rest: &[u8]) -> (Vec<u8>, usize) {
    let name_bytes = utf16(name);
    let rest_at = (header + name_bytes.len()).next_multiple_of(8);
    let mut a = vec![0; (rest_at + rest.len()).next_multiple_of(8)];
    let length = a.len() as u32;
    put(&mut a, 0, &kind.to_le_bytes());
    put(&mut a, 4, &length.to_le_bytes());
    a[9] = (name_bytes.len() / 2) as u8;
    put(&mut a, 10, &(header as u16).to_le_bytes());
    put(&mut a, 14, &id.to_le_bytes());
    put(&mut a, header, &name_bytes);
    put(&mut a, rest_at, rest);
    (a, rest_at)
}

/// An attribute whose value is stored in the record.
pub fn resident(kind: u32, id: u16, name: &str, value: &[u8]) -> Vec<u8> {
    let (mut a, value_at) = attribute(kind, id, name, 24, value);
    put(&mut a, 16, &(value.len() as u32).to_le_bytes());
    put(&mut a, 20, &(value_at as u16).to_le_bytes());
    a
}

/// An attribute stored elsewhere. `clusters` is the range of the file that `runs` covers.
pub fn non_resident(
    kind: u32,
    id: u16,
    name: &str,
    clusters: std::ops::Range<u64>,
    runs: &[u8],
    size: u64,
) -> Vec<u8> {
    let (mut a, runs_at) = attribute(kind, id, name, 64, runs);
    a[8] = 1;
    put(&mut a, 16, &clusters.start.to_le_bytes());
    put(&mut a, 24, &clusters.end.wrapping_sub(1).to_le_bytes());
    put(&mut a, 32, &(runs_at as u16).to_le_bytes());
    put(&mut a, 48, &size.to_le_bytes());
    a
}

/// `$STANDARD_INFORMATION` with these two dates.
pub fn dates(created: u64, modified: u64) -> Vec<u8> {
    let mut v = vec![0; 72];
    put(&mut v, 0, &created.to_le_bytes());
    put(&mut v, 8, &modified.to_le_bytes());
    put(&mut v, 32, &0x20u32.to_le_bytes());
    resident(STANDARD_INFORMATION, 0, "", &v)
}

/// A file reference as stored: 48 bits of record number, 16 bits of sequence.
pub fn reference(record: u64, sequence: u16) -> u64 {
    record | u64::from(sequence) << 48
}

/// `$FILE_NAME`. `space` is 0 case-sensitive, 1 long, 2 short, 3 both.
pub fn file_name(id: u16, parent: u64, created: u64, name: &str, space: u8) -> Vec<u8> {
    let name = utf16(name);
    let mut v = vec![0; 66 + name.len()];
    put(&mut v, 0, &parent.to_le_bytes());
    put(&mut v, 8, &created.to_le_bytes());
    v[64] = (name.len() / 2) as u8;
    v[65] = space;
    put(&mut v, 66, &name);
    resident(FILE_NAME, id, "", &v)
}

/// One line of an attribute list.
pub fn list_entry(kind: u32, id: u16, first_cluster: u64, holder: u64) -> Vec<u8> {
    let mut e = vec![0; 32];
    put(&mut e, 0, &kind.to_le_bytes());
    put(&mut e, 4, &32u16.to_le_bytes());
    e[7] = 26;
    put(&mut e, 8, &first_cluster.to_le_bytes());
    put(&mut e, 16, &holder.to_le_bytes());
    put(&mut e, 24, &id.to_le_bytes());
    e
}

/// A record in use that holds these attributes. Its sequence is 5. `base` is 0 or the
/// reference of the record that this one continues.
pub fn record_with(attributes: &[Vec<u8>], flags: u16, base: u64) -> Vec<u8> {
    let mut r = file_record();
    let mut at = FIRST_ATTRIBUTE;
    for a in attributes {
        put(&mut r, at, a);
        at += a.len();
    }
    put(&mut r, at, &[0xFF; 4]);
    put(&mut r, 22, &flags.to_le_bytes());
    put(&mut r, 24, &(at as u32 + 8).to_le_bytes());
    put(&mut r, 32, &base.to_le_bytes());
    r
}

/// Where `image` puts the MFT, and how many clusters the whole volume has.
pub const MFT_CLUSTER: u64 = 4;
pub const VOLUME_CLUSTERS: u64 = 256;

/// How many records the MFT in `image` has room for: 16 clusters.
pub const RECORD_COUNT: u64 = 64;

/// A 1 MB volume with these records at these numbers. Other records were never used, except
/// record 0, which describes an MFT in one piece unless it is given.
pub fn image(records: &[(u64, Vec<u8>)]) -> Vec<u8> {
    let clusters = RECORD_COUNT / 4;
    let runs = [0x11, clusters as u8, MFT_CLUSTER as u8, 0];
    image_with_mft(records, &runs, |record| {
        MFT_CLUSTER as usize * 4096 + record as usize * RECORD_SIZE
    })
}

/// The same, with the MFT's run list, and where that puts each record.
pub fn image_with_mft(
    records: &[(u64, Vec<u8>)],
    runs: &[u8],
    place: impl Fn(u64) -> usize,
) -> Vec<u8> {
    volume(VOLUME_CLUSTERS, RECORD_COUNT, records, runs, place)
}

/// The same, with room for `record_count` records (a multiple of 4) in an MFT in one piece.
pub fn large_image(record_count: u64, records: &[(u64, Vec<u8>)]) -> Vec<u8> {
    let clusters = record_count / 4;
    let runs = [run(clusters as u32, MFT_CLUSTER as i32), vec![0]].concat();
    volume(
        MFT_CLUSTER + clusters,
        record_count,
        records,
        &runs,
        |record| MFT_CLUSTER as usize * 4096 + record as usize * RECORD_SIZE,
    )
}

/// One run of a run list, with both numbers stored in 4 bytes.
pub fn run(clusters: u32, distance: i32) -> Vec<u8> {
    let mut r = vec![0x44];
    r.extend(clusters.to_le_bytes());
    r.extend(distance.to_le_bytes());
    r
}

fn volume(
    clusters: u64,
    record_count: u64,
    records: &[(u64, Vec<u8>)],
    runs: &[u8],
    place: impl Fn(u64) -> usize,
) -> Vec<u8> {
    let mut v = vec![0; clusters as usize * 4096];
    let mut boot = boot_sector();
    put(&mut boot, 40, &(clusters * 8).to_le_bytes());
    put(&mut boot, 48, &MFT_CLUSTER.to_le_bytes());
    put(&mut v, 0, &boot);

    let size = record_count * RECORD_SIZE as u64;
    let table = mft_record(record_count / 4, runs, size);
    for (number, record) in [(0, table)].iter().chain(records) {
        let mut record = record.clone();
        apply_fixups(&mut record, 0x0207);
        put(&mut v, place(*number), &record);
    }
    v
}

/// Record 0, which describes the MFT itself.
pub fn mft_record(clusters: u64, runs: &[u8], size: u64) -> Vec<u8> {
    record_with(
        &[
            dates(1, 1),
            file_name(1, reference(5, 5), 1, "$MFT", 3),
            non_resident(DATA, 2, "", 0..clusters, runs, size),
        ],
        1,
        0,
    )
}
