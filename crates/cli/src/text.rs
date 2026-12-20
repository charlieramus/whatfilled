//! Small pieces of text.

use whatfilled_helper::{LocalTime, Space};

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Replaces everything in a name that could change what the terminal shows around it: control
/// characters, line breaks, and marks that turn the direction of the text.
pub fn safe(text: &str) -> String {
    let changes_the_screen = |c: char| {
        c.is_control()
            || matches!(c,
                '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{2028}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
    };
    text.chars()
        .map(|c| if changes_the_screen(c) { '\u{FFFD}' } else { c })
        .collect()
}

/// As Windows shows sizes: 1 KB is 1024 bytes.
pub fn size(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = "bytes";
    for larger in ["KB", "MB", "GB", "TB", "PB"] {
        // Not 1024, so that nothing is rounded to 1024 of a unit.
        if value < 1023.5 {
            break;
        }
        value /= 1024.0;
        unit = larger;
    }
    match unit {
        "GB" | "TB" | "PB" => format!("{value:.1} {unit}"),
        _ => format!("{value:.0} {unit}"),
    }
}

/// How full a drive is: "14.2 GB free of 476.0 GB".
pub fn space(Space { free, total }: Space) -> String {
    format!("{} free of {}", size(free), size(total))
}

/// With commas between the thousands.
pub fn number(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// "1 file", "2 files".
pub fn count(many: u64, what: &str) -> String {
    let s = if many == 1 { "" } else { "s" };
    format!("{} {what}{s}", number(many))
}

/// Such as "Dec 1", with the year if it is not `this_year`, and the time if it is wanted.
pub fn date(time: Option<LocalTime>, this_year: u16, with_time: bool) -> String {
    let Some(time) = time else {
        return "unknown date".into();
    };
    let month = usize::from(time.month)
        .checked_sub(1)
        .and_then(|at| MONTHS.get(at))
        .unwrap_or(&"?");
    let mut text = format!("{month} {}", time.day);
    if time.year != this_year {
        text += &format!(" {}", time.year);
    }
    if with_time {
        text += &format!(" {:02}:{:02}", time.hour, time.minute);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page of the demo and the window checks the same examples: ui/page-tests.
    #[test]
    fn the_same_words_as_on_the_page() {
        let mut checked = 0;
        for line in include_str!("../tests/words.txt").lines() {
            let Some((kind, rest)) = line.split_once(": ").filter(|_| !line.starts_with('#'))
            else {
                continue;
            };
            let (given, expected) = rest.split_once(" => ").unwrap_or((rest, ""));
            let numbers = || given.split(' ').map(|part| part.parse::<u64>().unwrap());
            let found = match kind {
                "size" => size(given.parse().unwrap()),
                "space" => {
                    let parts: Vec<u64> = numbers().collect();
                    space(Space::new(parts[0], parts[1]).unwrap())
                }
                "files" => count(given.parse().unwrap(), "file"),
                "safe" => {
                    let marks = given
                        .split(' ')
                        .map(|hex| u32::from_str_radix(hex, 16).unwrap());
                    safe(
                        &marks
                            .map(|mark| char::from_u32(mark).unwrap())
                            .collect::<String>(),
                    )
                }
                "date" => {
                    let parts: Vec<u16> = numbers().map(|part| part as u16).collect();
                    let time = LocalTime {
                        year: parts[0],
                        month: parts[1],
                        day: parts[2],
                        hour: parts[3],
                        minute: parts[4],
                    };
                    date(Some(time), parts[5], parts[6] == 1)
                }
                // Checked where the report is written.
                "sentence" => continue,
                _ => panic!("{line}"),
            };
            assert_eq!(found, expected, "{line}");
            checked += 1;
        }
        assert!(checked > 20);
    }

    #[test]
    fn names_cannot_change_the_screen() {
        for (name, expected) in [
            ("normal name.txt", "normal name.txt"),
            ("Žluťoučký 日本語 📁", "Žluťoučký 日本語 📁"),
            ("red \u{1b}[31m", "red \u{FFFD}[31m"),
            ("\r\n\t\u{9b}", "\u{FFFD}\u{FFFD}\u{FFFD}\u{FFFD}"),
            ("a\u{202E}gpj.exe", "a\u{FFFD}gpj.exe"),
            ("a\u{2028}b\u{2066}c\u{FEFF}", "a\u{FFFD}b\u{FFFD}c\u{FFFD}"),
        ] {
            assert_eq!(safe(name), expected);
        }
    }

    #[test]
    fn sizes() {
        const GB: u64 = 1 << 30;
        for (bytes, expected) in [
            (0, "0 bytes"),
            (1023, "1023 bytes"),
            (1024, "1 KB"),
            (100 << 20, "100 MB"),
            (GB - 1, "1.0 GB"),
            (40 * GB, "40.0 GB"),
            (1023 * GB + GB * 6 / 10, "1.0 TB"),
            (u64::MAX, "16384.0 PB"),
        ] {
            assert_eq!(size(bytes), expected, "{bytes}");
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(number(0), "0");
        assert_eq!(number(999), "999");
        assert_eq!(number(1000), "1,000");
        assert_eq!(number(1_234_567), "1,234,567");
        assert_eq!(count(1, "file"), "1 file");
        assert_eq!(count(0, "file"), "0 files");
    }

    #[test]
    fn dates() {
        let time = LocalTime {
            year: 2026,
            month: 12,
            day: 1,
            hour: 9,
            minute: 5,
        };
        assert_eq!(date(Some(time), 2026, false), "Dec 1");
        assert_eq!(date(Some(time), 2026, true), "Dec 1 09:05");
        assert_eq!(date(Some(time), 2027, false), "Dec 1 2026");
        assert_eq!(date(None, 2026, false), "unknown date");
    }
}
