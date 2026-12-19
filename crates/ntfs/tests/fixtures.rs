//! Checks that the test volume really contains the cases it was made for. These tests do not
//! use the parser: they compare what Windows reported with what each case needs.

mod common;

use common::{Fixture, fixtures_dir};

const SPARSE: u64 = 0x200;
const COMPRESSED: u64 = 0x800;

#[test]
fn image_starts_with_an_ntfs_boot_sector() {
    let image = Fixture::load("basic").image;
    assert_eq!(&image[3..11], b"NTFS    ");
    assert_eq!(&image[510..512], &[0x55, 0xAA]);
}

#[test]
fn sizes_and_storage_cases() {
    let fixture = Fixture::load("basic");

    let empty = fixture.case("empty")[0];
    assert_eq!((empty.size, empty.runs), (Some(0), Some(0)));

    let tiny = fixture.case("tiny")[0];
    assert!(tiny.size > Some(0));
    assert_eq!(tiny.runs, Some(0), "not stored inside its record");

    let normal = fixture.case("normal")[0];
    assert!(normal.runs >= Some(1));
    assert!(normal.on_disk >= normal.size);

    let fragmented = fixture.case("fragmented")[0];
    assert!(fragmented.runs > Some(1), "Windows kept it in one piece");
    assert_eq!(fragmented.attributes.unwrap() & (SPARSE | COMPRESSED), 0);

    let sparse = fixture.case("sparse")[0];
    assert_ne!(sparse.attributes.unwrap() & SPARSE, 0);
    assert!(sparse.on_disk > Some(0) && sparse.on_disk < sparse.size);

    let compressed = fixture.case("compressed")[0];
    assert_ne!(compressed.attributes.unwrap() & COMPRESSED, 0);
    assert!(compressed.on_disk > Some(0) && compressed.on_disk < compressed.size);
}

#[test]
fn name_cases() {
    let fixture = Fixture::load("basic");

    let stream = fixture.case("stream");
    assert!(stream.iter().any(|row| row.kind == "file"));
    assert!(stream.iter().any(|row| row.kind == "stream"));

    for (case, names) in [("two-names", 2), ("many-names", 30)] {
        let rows = fixture.case(case);
        assert_eq!(rows.len(), names);
        for row in rows.iter() {
            assert_eq!(row.names, Some(names as u64));
            assert_eq!(row.record, rows[0].record);
        }
    }

    assert!(fixture.case("short-name")[0].short_name.is_some());
    assert!(fixture.case("deep")[0].path.matches('\\').count() > 30);
    assert!(
        fixture
            .case("other-scripts")
            .iter()
            .all(|row| !row.path.is_ascii())
    );
    // Emoji need two UTF-16 units each, unlike the names above.
    assert!(
        fixture.case("emoji")[0]
            .path
            .chars()
            .any(|c| c.len_utf16() == 2)
    );
}

#[test]
fn history_cases() {
    let fixture = Fixture::load("basic");

    assert!(fixture.case("deleted").iter().all(|row| row.kind == "gone"));

    let renamed = fixture.case("renamed");
    assert!(renamed.iter().any(|row| row.kind == "gone"));
    assert!(renamed.iter().any(|row| row.kind == "file"));

    // 2019-01-01 and 2020-01-01 as FILETIMEs.
    let year_2019 = 131_907_744_000_000_000..132_223_104_000_000_000;
    let set_back = fixture.case("set-back")[0];
    assert!(year_2019.contains(&set_back.created.unwrap()));
    assert!(!year_2019.contains(&set_back.first_created.unwrap()));
}

#[test]
fn compressed_fixtures_stay_under_2_mb() {
    let total: u64 = std::fs::read_dir(fixtures_dir())
        .unwrap()
        .map(|entry| entry.unwrap().metadata().unwrap().len())
        .sum();
    assert!(total < 2_000_000, "fixtures take {total} bytes");
}
