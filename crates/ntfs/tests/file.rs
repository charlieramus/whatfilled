//! Stage 4: what is inside a record, and files that need more than one.

mod common;

use common::Fixture;
use whatfilled_made_up::build::*;
use whatfilled_ntfs::{Attribute, Content, Error, File, FileName, FileRecord, Volume};

const ROOT: u64 = 5;
const FILE: u64 = 40;
const OTHER: u64 = 41;

type Attributes = Vec<Vec<u8>>;

/// The sequence that `record_with` gives every record.
const SEQUENCE: u16 = 5;

fn this(record: u64) -> u64 {
    reference(record, SEQUENCE)
}

fn name(id: u16, text: &str) -> Vec<u8> {
    file_name(id, this(ROOT), 77, text, 3)
}

/// Reads record `FILE` from a volume with these records.
fn read(records: &[(u64, Vec<u8>)]) -> Result<File, Error> {
    let image = image(records);
    Volume::open(image.as_slice()).unwrap().file(FILE)
}

fn read_one(attributes: &[Vec<u8>]) -> Result<File, Error> {
    read(&[(FILE, record_with(attributes, 1, 0))])
}

fn is_refused(result: &Result<File, Error>) -> bool {
    matches!(result, Err(Error::BadRecord(_) | Error::Truncated { .. }))
}

// ---- Against Windows ----------------------------------------------------------------------

#[test]
fn every_row_matches_windows() {
    let fixture = Fixture::load("basic");
    let volume = Volume::open(fixture.image.as_slice()).unwrap();
    for row in &fixture.rows {
        let Some(number) = row.record else { continue };
        let path = &row.path;
        let file = volume.file(number).unwrap();
        assert_eq!(Some(file.info.created), row.created, "{path}");
        assert_eq!(Some(file.info.modified), row.modified, "{path}");
        assert_eq!(Some(file.names.len() as u64), row.names, "{path}");
        // Windows adds the folder flag (0x10) itself.
        let flags = u64::from(file.info.flags);
        assert_eq!(flags, row.attributes.unwrap() & !0x10, "{path}");
        if row.kind == "dir" {
            continue;
        }

        let last = path.rsplit('\\').next().unwrap();
        let (last, stream) = last.split_once(':').unwrap_or((last, ""));
        let name = file.names.iter().find(|n| n.name == last).expect(path);
        if row.first_created.is_some() {
            assert_eq!(Some(name.created), row.first_created, "{path}");
        }
        let stream = file.streams.iter().find(|s| s.name == stream).expect(path);
        assert_eq!(Some(stream.size), row.size, "{path}");
        assert_eq!(Some(stream.on_disk), row.on_disk, "{path}");
        let pieces = stream.runs.iter().filter(|run| run.start.is_some()).count();
        assert_eq!(Some(pieces as u64), row.runs, "{path}");
    }
}

#[test]
fn the_short_name_matches_windows() {
    let fixture = Fixture::load("basic");
    let row = fixture.case("short-name")[0];
    let volume = Volume::open(fixture.image.as_slice()).unwrap();
    let record = volume.record(row.record.unwrap()).unwrap();
    let names: Vec<FileName> = record
        .attributes()
        .map(Result::unwrap)
        .filter(|a| a.kind == Attribute::FILE_NAME)
        .map(|a| match a.content {
            Content::Resident(value) => FileName::parse(value).unwrap(),
            Content::NonResident(_) => panic!("name outside the record"),
        })
        .collect();
    let short: Vec<_> = names.iter().filter(|n| n.is_short).collect();
    assert_eq!(names.len(), 2);
    assert_eq!(short.len(), 1);
    assert_eq!(Some(&short[0].name), row.short_name.as_ref());
}

// ---- One record ---------------------------------------------------------------------------

#[test]
fn dates_names_and_a_small_stream() {
    let file = read_one(&[
        dates(11, 22),
        file_name(1, this(ROOT), 33, "LONGNA~1.TXT", 2),
        file_name(2, this(ROOT), 33, "long name.txt", 1),
        resident(DATA, 3, "", b"hello"),
    ])
    .unwrap();
    assert_eq!((file.info.created, file.info.modified), (11, 22));
    assert_eq!(file.names.len(), 1, "the short name should be dropped");
    assert_eq!(file.names[0].name, "long name.txt");
    assert_eq!(file.names[0].created, 33);
    assert_eq!(file.names[0].parent.record, ROOT);
    assert_eq!(file.names[0].parent.sequence, SEQUENCE);
    assert_eq!((file.streams[0].size, file.streams[0].on_disk), (5, 0));
}

#[test]
fn a_short_name_is_kept_if_there_is_nothing_else() {
    let short = file_name(1, this(ROOT), 33, "ONLY.TXT", 2);
    let file = read_one(&[dates(1, 2), short]).unwrap();
    assert_eq!(file.names[0].name, "ONLY.TXT");
}

#[test]
fn gaps_take_no_space() {
    // 4 clusters, a gap of 12, then 4 more.
    let runs = [0x11, 4, 0x40, 0x01, 12, 0x11, 4, 0x08, 0];
    let file = read_one(&[
        dates(1, 2),
        name(1, "sparse"),
        non_resident(DATA, 2, "", 0..20, &runs, 80_000),
    ])
    .unwrap();
    assert_eq!(file.streams[0].size, 80_000);
    assert_eq!(file.streams[0].on_disk, 8 * 4096);
}

#[test]
fn named_streams_are_kept_apart() {
    let file = read_one(&[
        dates(1, 2),
        name(1, "file"),
        resident(DATA, 2, "", b"abc"),
        resident(DATA, 3, "Zone.Identifier", b"defgh"),
        non_resident(DATA, 4, "big", 0..2, &[0x11, 2, 0x40, 0], 8000),
    ])
    .unwrap();
    let mut found: Vec<_> = file
        .streams
        .iter()
        .map(|s| (s.name.as_str(), s.size, s.on_disk))
        .collect();
    found.sort_unstable();
    assert_eq!(
        found,
        [("", 3, 0), ("Zone.Identifier", 5, 0), ("big", 8000, 8192)]
    );
}

#[test]
fn bad_attributes_are_refused() {
    let data = |range, runs: &[u8], size| non_resident(DATA, 2, "", range, runs, size);
    let with = |at: usize, value: &[u8]| {
        let mut a = resident(DATA, 2, "", b"hello");
        put(&mut a, at, value);
        a
    };
    let cases = [
        ("length 0", with(4, &[0; 4])),
        ("length past the end", with(4, &u32::MAX.to_le_bytes())),
        ("value past the end", with(16, &100u32.to_le_bytes())),
        ("value starts outside", with(20, &u16::MAX.to_le_bytes())),
        (
            "fewer runs than clusters",
            data(0..3, &[0x11, 2, 0x40, 0], 100),
        ),
        (
            "more runs than clusters",
            data(0..1, &[0x11, 2, 0x40, 0], 100),
        ),
        (
            "larger than its runs",
            data(0..2, &[0x11, 2, 0x40, 0], 8193),
        ),
        (
            "outside the volume",
            data(0..2, &[0x21, 2, 0xFF, 0x00, 0], 100),
        ),
        ("does not start at 0", data(1..3, &[0x11, 2, 0x40, 0], 100)),
    ];
    for (case, attribute) in cases {
        let result = read_one(&[dates(1, 2), name(1, "bad"), attribute]);
        assert!(is_refused(&result), "{case}: {result:?}");
    }
    assert!(is_refused(&read_one(&[name(1, "no dates")])));
}

#[test]
fn no_end_mark() {
    let mut r = record_with(&[dates(1, 2)], 1, 0);
    let used = u32::from_le_bytes(r[24..28].try_into().unwrap()) - 8;
    put(&mut r, 24, &used.to_le_bytes());
    apply_fixups(&mut r, 9);
    let record = FileRecord::parse(&r).unwrap();
    let found: Vec<_> = record.attributes().collect();
    assert_eq!(found.len(), 2, "one attribute, then one error");
    assert!(found[0].is_ok() && found[1].is_err());
}

#[test]
fn deleted_files_and_continuations_are_not_files() {
    let parts = [dates(1, 2), name(1, "x")];
    assert!(is_refused(&read(&[(FILE, record_with(&parts, 0, 0))])));
    let continuation = record_with(&parts, 1, this(OTHER));
    assert!(is_refused(&read(&[(FILE, continuation)])));
}

// ---- More than one record -----------------------------------------------------------------

/// A file whose data is split over its own record and `OTHER`.
fn split_file() -> (Attributes, Attributes, Attributes) {
    let list = vec![
        list_entry(STANDARD_INFORMATION, 0, 0, this(FILE)),
        list_entry(FILE_NAME, 1, 0, this(FILE)),
        list_entry(DATA, 2, 0, this(FILE)),
        list_entry(DATA, 7, 2, this(OTHER)),
        list_entry(FILE_NAME, 8, 0, this(OTHER)),
    ];
    let own = vec![
        dates(1, 2),
        name(1, "first"),
        non_resident(DATA, 2, "", 0..2, &[0x11, 2, 0x40, 0], 20_000),
    ];
    let other = vec![
        name(8, "second"),
        non_resident(DATA, 7, "", 2..5, &[0x11, 3, 0x50, 0], 0),
    ];
    (list, own, other)
}

fn read_split(list: &[Vec<u8>], own: &[Vec<u8>], other: Vec<u8>) -> Result<File, Error> {
    let mut own = own.to_vec();
    own.insert(1, resident(ATTRIBUTE_LIST, 9, "", &list.concat()));
    read(&[(FILE, record_with(&own, 1, 0)), (OTHER, other)])
}

#[test]
fn a_file_can_continue_in_another_record() {
    let (list, own, other) = split_file();
    let file = read_split(&list, &own, record_with(&other, 1, this(FILE))).unwrap();
    let names: Vec<_> = file.names.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["first", "second"]);
    assert_eq!(file.streams.len(), 1);
    assert_eq!(file.streams[0].size, 20_000);
    assert_eq!(file.streams[0].on_disk, 5 * 4096);
}

#[test]
fn a_long_attribute_list_is_stored_outside_the_record() {
    let (list, own, other) = split_file();
    let bytes = list.concat();
    let mut own = own;
    let outside = non_resident(
        ATTRIBUTE_LIST,
        9,
        "",
        0..1,
        &[0x11, 1, 0x60, 0],
        bytes.len() as u64,
    );
    own.insert(1, outside);
    let mut image = image(&[
        (FILE, record_with(&own, 1, 0)),
        (OTHER, record_with(&other, 1, this(FILE))),
    ]);
    put(&mut image, 0x60 * 4096, &bytes);
    let file = Volume::open(image.as_slice()).unwrap().file(FILE).unwrap();
    assert_eq!(file.streams[0].on_disk, 5 * 4096);
}

#[test]
fn a_missing_part_of_the_data_is_refused() {
    let (mut list, own, other) = split_file();
    list.remove(2);
    let result = read_split(&list, &own, record_with(&other, 1, this(FILE)));
    assert!(is_refused(&result));
}

#[test]
fn a_list_must_agree_with_the_records_it_names() {
    let (list, own, other) = split_file();
    let good = |base| record_with(&other, 1, base);

    assert!(is_refused(&read_split(&list, &own, good(this(39)))));
    assert!(is_refused(&read_split(&list, &own, good(0))));
    let deleted = record_with(&other, 0, this(FILE));
    assert!(is_refused(&read_split(&list, &own, deleted)));

    let mut reused = good(this(FILE));
    put(&mut reused, 16, &6u16.to_le_bytes());
    assert!(is_refused(&read_split(&list, &own, reused)));

    let mut missing = list.clone();
    missing.push(list_entry(DATA, 99, 0, this(OTHER)));
    assert!(is_refused(&read_split(&missing, &own, good(this(FILE)))));
}

#[test]
fn lists_that_point_at_themselves_or_each_other_end_in_an_error() {
    let (list, own, other) = split_file();

    let mut itself = list.clone();
    itself.push(list_entry(ATTRIBUTE_LIST, 9, 0, this(FILE)));
    let result = read_split(&itself, &own, record_with(&other, 1, this(FILE)));
    assert!(is_refused(&result));

    // Record 41 continues 40, and has a list that points back at 40.
    let back = list_entry(DATA, 2, 0, this(FILE));
    let mut circular = other.clone();
    circular.insert(0, resident(ATTRIBUTE_LIST, 9, "", &back));
    let result = read_split(&list, &own, record_with(&circular, 1, this(FILE)));
    assert!(is_refused(&result));
}

#[test]
fn bad_attribute_lists_are_refused() {
    let (list, own, other) = split_file();
    let other = record_with(&other, 1, this(FILE));
    for length in [0u16, 8, 25, 33, u16::MAX] {
        let mut bad = list.clone();
        put(bad.last_mut().unwrap(), 4, &length.to_le_bytes());
        let result = read_split(&bad, &own, other.clone());
        assert!(is_refused(&result), "entry length {length}");
    }
    // A list that claims to be larger than NTFS allows must not reserve that much memory.
    let huge = non_resident(
        ATTRIBUTE_LIST,
        9,
        "",
        0..1 << 40,
        &[0x16, 0, 0, 0, 0, 0, 1, 0x40, 0],
        1 << 52,
    );
    assert!(is_refused(&read_one(&[dates(1, 2), huge])));
}
