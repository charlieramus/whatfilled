//! Loads a test volume and the answers Windows gave about it.
//!
//! Both files are made by `scripts/make-fixtures.ps1`.

// Each test file uses a different part of this module.
#![allow(dead_code)]

pub mod build;

use flate2::read::GzDecoder;
use std::fs::{self, File};
use std::io::Read;
use std::path::PathBuf;

/// One line of a manifest. Dates are Windows FILETIMEs: 100 ns units since 1601-01-01 UTC.
#[derive(Debug, Clone)]
pub struct Row {
    /// The test case this path covers, or `None` for a file that is just there.
    pub case: Option<String>,
    /// `file`, `dir`, `stream`, or `gone` for a path that must not be found.
    pub kind: String,
    /// Relative to the volume, with backslashes. Streams are `path:stream`.
    pub path: String,
    pub size: Option<u64>,
    /// Allocated clusters in bytes. 0 if the data is stored inside the record.
    pub on_disk: Option<u64>,
    pub created: Option<u64>,
    /// The creation date before anything changed it. It is what `$FILE_NAME` should hold;
    /// Windows has no call that reads that attribute's dates directly.
    pub first_created: Option<u64>,
    pub modified: Option<u64>,
    /// Number of hard links. Short names are not counted.
    pub names: Option<u64>,
    /// MFT record number. Paths with the same number are the same file.
    pub record: Option<u64>,
    /// Number of separate pieces on disk. 0 if empty or stored inside the record.
    pub runs: Option<u64>,
    pub attributes: Option<u64>,
    pub short_name: Option<String>,
}

pub struct Fixture {
    pub image: Vec<u8>,
    pub rows: Vec<Row>,
}

const HEADER: &str = "case\tkind\tpath\tsize\ton_disk\tcreated\tfirst_created\tmodified\tnames\trecord\truns\tattributes\tshort_name";

pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

impl Fixture {
    pub fn load(name: &str) -> Fixture {
        let image_path = fixtures_dir().join(format!("{name}.ntfs.gz"));
        let file = File::open(&image_path).unwrap_or_else(|e| {
            panic!(
                "{}: {e}. Run scripts/make-fixtures.ps1",
                image_path.display()
            )
        });
        let mut image = Vec::new();
        GzDecoder::new(file).read_to_end(&mut image).unwrap();

        let manifest = fs::read_to_string(fixtures_dir().join(format!("{name}.tsv"))).unwrap();
        let mut lines = manifest.lines();
        assert_eq!(lines.next(), Some(HEADER), "unexpected manifest columns");
        Fixture {
            image,
            rows: lines.map(parse_row).collect(),
        }
    }

    /// Every row of one test case. Fails if there is none.
    pub fn case(&self, name: &str) -> Vec<&Row> {
        let rows: Vec<&Row> = self
            .rows
            .iter()
            .filter(|row| row.case.as_deref() == Some(name))
            .collect();
        assert!(!rows.is_empty(), "no manifest row for case {name}");
        rows
    }
}

fn parse_row(line: &str) -> Row {
    let fields: Vec<&str> = line.split('\t').collect();
    assert_eq!(fields.len(), 13, "wrong number of columns: {line}");
    let text = |i: usize| (fields[i] != "-").then(|| fields[i].to_owned());
    let number = |i: usize| {
        text(i).map(|value| {
            match value.strip_prefix("0x") {
                Some(hex) => u64::from_str_radix(hex, 16),
                None => value.parse(),
            }
            .unwrap_or_else(|e| panic!("column {i}: {e}: {line}"))
        })
    };
    Row {
        case: text(0),
        kind: fields[1].to_owned(),
        path: fields[2].to_owned(),
        size: number(3),
        on_disk: number(4),
        created: number(5),
        first_created: number(6),
        modified: number(7),
        names: number(8),
        record: number(9),
        runs: number(10),
        attributes: number(11),
        short_name: text(12),
    }
}
