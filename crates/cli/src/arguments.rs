use whatfilled_helper::midnight;

const HOUR: u64 = 36_000_000_000;
const DEFAULT_DAYS: u64 = 7;
/// Longer than any drive has existed. It only keeps the numbers small.
const MOST_DAYS: u64 = 36_500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Since {
    /// This long before now, in 100 ns units.
    Ago(u64),
    /// A date as NTFS stores it.
    Date(u64),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Version,
    Look(char, Since),
}

/// # Errors
/// One line that says what to type.
pub fn parse(arguments: &[String], now: u64) -> Result<Command, String> {
    let mut drive = None;
    let mut since = None;
    let mut rest = arguments.iter().map(String::as_str);
    while let Some(argument) = rest.next() {
        let value = match argument {
            "--help" | "-h" | "/?" => return Ok(Command::Help),
            "--version" | "-V" => return Ok(Command::Version),
            "--since" => rest
                .next()
                .ok_or("--since needs a time after it, for example: --since 7d")?,
            _ => match argument.strip_prefix("--since=") {
                Some(value) => value,
                None if argument.starts_with('-') => {
                    return Err(format!(
                        "There is no option {argument}. Type for example: whatfilled C: --since 7d"
                    ));
                }
                None if drive.is_some() => {
                    return Err(format!(
                        "{argument} is too much. Type for example: whatfilled C: --since 7d"
                    ));
                }
                None => {
                    drive = Some(parse_drive(argument)?);
                    continue;
                }
            },
        };
        if since.replace(parse_since(value, now)?).is_some() {
            return Err("Give --since only once, for example: whatfilled C: --since 7d".into());
        }
    }
    let drive = drive.ok_or("Say which drive to look at, for example: whatfilled C:")?;
    let since = since.unwrap_or(Since::Ago(DEFAULT_DAYS * 24 * HOUR));
    Ok(Command::Look(drive, since))
}

/// `C`, `C:` or `C:\`, which is what PowerShell types when it completes a name.
fn parse_drive(text: &str) -> Result<char, String> {
    let mut letters = text.chars();
    let letter = letters.next().filter(char::is_ascii_alphabetic);
    match (letter, letters.as_str()) {
        (Some(letter), "" | ":" | r":\") => Ok(letter.to_ascii_uppercase()),
        _ => Err(format!(
            "{text} is not a drive. Type its letter, for example: whatfilled C:"
        )),
    }
}

fn parse_since(text: &str, now: u64) -> Result<Since, String> {
    let mistake = || {
        format!(
            "--since does not understand {text}. Type days (7d), hours (24h) or a date (2026-12-01)."
        )
    };
    for (unit, hours) in [('d', 24), ('h', 1)] {
        if let Some(number) = text.strip_suffix(unit) {
            let hours = number
                .parse::<u64>()
                .ok()
                .filter(|_| number.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|number| number.checked_mul(hours))
                .filter(|hours| (1..=MOST_DAYS * 24).contains(hours))
                .ok_or_else(mistake)?;
            return Ok(Since::Ago(hours * HOUR));
        }
    }
    let date = parse_date(text).ok_or_else(mistake)?;
    if date > now {
        return Err(format!(
            "{text} is in the future. Type a date that has passed, or for example 7d."
        ));
    }
    Ok(Since::Date(date))
}

/// Midnight in local time at the start of a day such as 2026-12-01.
fn parse_date(text: &str) -> Option<u64> {
    let digits = |text: &str, length| {
        let right = text.len() == length && text.bytes().all(|b| b.is_ascii_digit());
        right.then(|| text.parse::<u16>().ok()).flatten()
    };
    let mut parts = text.split('-');
    let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    midnight(digits(year, 4)?, digits(month, 2)?, digits(day, 2)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use whatfilled_helper::local_time;

    fn now() -> u64 {
        midnight(2026, 12, 19).unwrap() + 15 * HOUR
    }

    fn run(line: &str) -> Result<Command, String> {
        let arguments: Vec<String> = line.split(' ').map(Into::into).collect();
        parse(&arguments, now())
    }

    #[test]
    fn what_is_accepted() {
        let week = Since::Ago(7 * 24 * HOUR);
        let date = Since::Date(midnight(2026, 12, 1).unwrap());
        for (line, expected) in [
            ("C", Command::Look('C', week)),
            ("c:", Command::Look('C', week)),
            (r"d:\", Command::Look('D', week)),
            ("C: --since 7d", Command::Look('C', week)),
            ("--since 24h C:", Command::Look('C', Since::Ago(24 * HOUR))),
            ("C: --since=1h", Command::Look('C', Since::Ago(HOUR))),
            ("C: --since 2026-12-01", Command::Look('C', date)),
            ("--help", Command::Help),
            ("C: --help", Command::Help),
            ("--version", Command::Version),
        ] {
            assert_eq!(run(line), Ok(expected), "{line}");
        }
    }

    #[test]
    fn a_mistake_gets_one_line_that_says_what_to_type() {
        for line in [
            "",
            "--since 7d",
            "C: --since",
            "C: --sinse 7d",
            "C: D:",
            "CD",
            "1:",
            r"C:\Users",
            "C: --since 7d --since 8d",
            "C: --since 0d",
            "C: --since -7d",
            "C: --since +7d",
            "C: --since 7",
            "C: --since d",
            "C: --since 7w",
            "C: --since 1.5d",
            "C: --since 36501d",
            "C: --since 99999999999999999999d",
            "C: --since 18446744073709551615d",
            "C: --since 2026-12-32",
            "C: --since 2026-02-29",
            "C: --since 2026-12",
            "C: --since 2026-1-1",
            "C: --since 2026-12-01-01",
            "C: --since 01-12-2026",
            "C: --since +026-12-01",
            "C: --since 2026-12-20",
            "C: --since yesterday",
        ] {
            let mistake = run(line).unwrap_err();
            assert!(!mistake.contains('\n'), "{line}: {mistake}");
            let example = ["whatfilled C:", "7d"];
            assert!(example.iter().any(|e| mistake.contains(e)), "{mistake}");
        }
        assert!(parse(&[], now()).unwrap_err().contains("whatfilled C:"));
    }

    #[test]
    fn a_date_starts_at_midnight_here() {
        // In every month, so that both kinds of time are there if this computer has them.
        for month in 1..=12 {
            let text = format!("2025-{month:02}-15");
            let Ok(Since::Date(date)) = parse_since(&text, now()) else {
                panic!("{text}");
            };
            let time = local_time(date).unwrap();
            let found = (time.month, time.day, time.hour, time.minute);
            assert_eq!(found, (month, 15, 0, 0));
        }
        // Today is allowed, and so is this moment.
        assert!(parse_since("2026-12-19", now()).is_ok());
        assert!(parse_since("2026-12-19", midnight(2026, 12, 19).unwrap()).is_ok());
    }
}
