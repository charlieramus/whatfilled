use whatfilled_ntfs::Entry;

use crate::{Sum, arrived_on};

const DAY: u64 = 24 * 3600 * 10_000_000;

/// For how long a file has been on the drive without a change. Never for how long nobody used it:
/// Windows' dates for that can't be trusted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Age {
    /// Up to 30 days.
    Month,
    /// Up to 6 months, which are 183 days here.
    HalfYear,
    /// Up to 365 days.
    Year,
    /// Up to 730 days.
    TwoYears,
    Older,
    /// A date is missing, or in the future.
    Unknown,
}

impl Age {
    /// All of them, from the newest to the oldest, and [`Age::Unknown`] last.
    pub const ALL: [Age; 6] = [
        Age::Month,
        Age::HalfYear,
        Age::Year,
        Age::TwoYears,
        Age::Older,
        Age::Unknown,
    ];

    /// Counts from the later of when the file arrived and when it was last changed. The last change
    /// alone would call a game old that was installed yesterday. `now` is when the list was finished.
    ///
    /// If one of the two dates is missing, the other one can't tell the age, because the missing one
    /// could be later.
    pub fn of(file: &Entry, now: u64) -> Age {
        let (arrived, modified) = (arrived_on(file), file.modified);
        if arrived == 0 || modified == 0 {
            return Age::Unknown;
        }
        let Some(age) = now.checked_sub(arrived.max(modified)) else {
            return Age::Unknown;
        };
        // The moment of a limit itself still belongs to the step before it.
        match age.div_ceil(DAY) {
            0..=30 => Age::Month,
            31..=183 => Age::HalfYear,
            184..=365 => Age::Year,
            366..=730 => Age::TwoYears,
            _ => Age::Older,
        }
    }

    /// As the page says it, after "not changed for". Both ends, because the steps are never added up:
    /// "up to 1 year" would sound as if the newer ones were in it.
    pub fn words(self) -> &'static str {
        match self {
            Age::Month => "up to 30 days",
            Age::HalfYear => "30 days to 6 months",
            Age::Year => "6 months to 1 year",
            Age::TwoYears => "1 to 2 years",
            Age::Older => "more than 2 years",
            Age::Unknown => "unknown",
        }
    }
}

/// How much of some files is in each step, in the order of [`Age::ALL`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ages(pub [Sum; 6]);

impl Ages {
    pub fn add(&mut self, age: Age, bytes: u64) {
        // `age as usize` is its place in `ALL`.
        if let Some(sum) = self.0.get_mut(age as usize) {
            sum.add(bytes);
        }
    }
}
