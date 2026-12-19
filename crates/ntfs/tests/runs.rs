//! Stage 4: run lists.

use whatfilled_ntfs::{Error, Run, parse_runs};

fn run(start: u64, clusters: u64) -> Run {
    Run {
        start: Some(start),
        clusters,
    }
}

fn gap(clusters: u64) -> Run {
    Run {
        start: None,
        clusters,
    }
}

#[test]
fn one_run() {
    // 0x21: one byte of length, two bytes of distance.
    assert_eq!(
        parse_runs(&[0x21, 0x18, 0x34, 0x56, 0]).unwrap(),
        [run(0x5634, 0x18)]
    );
}

#[test]
fn distances_count_from_the_previous_run() {
    // +0x100, then +0x10, then -0x20 (0xE0).
    let list = [0x21, 4, 0x00, 0x01, 0x11, 2, 0x10, 0x11, 1, 0xE0, 0];
    assert_eq!(
        parse_runs(&list).unwrap(),
        [run(0x100, 4), run(0x110, 2), run(0xF0, 1)]
    );
}

#[test]
fn a_gap_does_not_move_the_starting_point() {
    let list = [0x11, 4, 0x20, 0x01, 12, 0x11, 4, 0x08, 0];
    assert_eq!(
        parse_runs(&list).unwrap(),
        [run(0x20, 4), gap(12), run(0x28, 4)]
    );
}

#[test]
fn a_top_bit_needs_another_byte() {
    // 0x80 alone would be negative, so 128 is stored in two bytes.
    assert_eq!(
        parse_runs(&[0x22, 0x80, 0, 0x80, 0, 0]).unwrap(),
        [run(128, 128)]
    );
}

#[test]
fn an_empty_list() {
    assert_eq!(parse_runs(&[0]).unwrap(), []);
}

#[test]
fn bad_lists_are_refused() {
    let cases: [(&str, &[u8]); 10] = [
        ("nothing at all", &[]),
        ("no end mark", &[0x11, 4, 0x20]),
        ("cut short in the length", &[0x12, 4]),
        ("cut short in the distance", &[0x21, 4, 0x20]),
        ("no length", &[0x10, 0x20, 0]),
        ("length 0", &[0x11, 0, 0x20, 0]),
        ("negative length", &[0x11, 0xFF, 0x20, 0]),
        ("starts before the volume", &[0x11, 4, 0xF0, 0]),
        ("9-byte length", &[0x19, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0x20, 0]),
        (
            "distance overflows",
            &[
                0x81, 1, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F, 0x11, 1, 1, 0,
            ],
        ),
    ];
    for (name, list) in cases {
        assert!(
            matches!(parse_runs(list), Err(Error::BadRecord(_))),
            "{name}"
        );
    }
}
