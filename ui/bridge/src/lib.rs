//! The questions that the page can ask about a drive, and the answers, as JSON. The window and the
//! demo both use this, so that the page works the same in both.
//!
//! [`Session::ask`] takes a question such as `{"ask":"light","map":1,"from":1700000000000}`. The
//! answer is `{"ok":...}` or `{"error":"..."}`. All questions are in [`Question`].
//!
//! Dates are whole milliseconds since 1970, in UTC, as `Date.now()` gives them. Text from the drive is
//! passed on as it is, so the page must only ever show it as text.

#![forbid(unsafe_code)]
// What is on the drive and what the page asks are untrusted input, so this must give errors, not
// panic. Tests are exempt: see clippy.toml.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable
)]

mod answer;

use serde::{Deserialize, Serialize};
use whatfilled_arrivals::{Before, Category, Comparison, Period, compare};
use whatfilled_ntfs::Listing;
use whatfilled_view::{Canvas, Item, Layout, View};

/// The longest question, in bytes. The only long one has the start of every day.
const MAX_QUESTION: usize = 1024 * 1024;
/// The most days in a timeline: more than 100 years.
const MAX_DAYS: usize = 40_000;
/// The record of the drive's top folder.
const ROOT: u64 = 5;
/// From 1601, where NTFS starts to count, to 1970.
const MILLISECONDS_TO_1970: i64 = 11_644_473_600_000;

/// How full a drive is, in bytes, as Windows says it.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Space {
    pub free: u64,
    pub total: u64,
}

/// One drive that was read, and the map that the page shows of it.
#[derive(Debug)]
pub struct Session {
    view: View,
    letter: char,
    now: u64,
    space: Option<Space>,
    map: Option<(u32, Layout)>,
    maps: u32,
    /// What changed since a first reading of the same drive, if this is a second one.
    compared: Option<Compared>,
}

/// A first reading of a drive, kept small, to compare a second reading of the same drive with. Of the
/// names, it has only those of large files. It is only ever in memory.
#[derive(Debug)]
pub struct Earlier {
    before: Before,
    now: u64,
    space: Option<Space>,
}

impl Earlier {
    /// The bytes that this takes.
    pub fn memory(&self) -> usize {
        self.before.memory()
    }
}

/// The comparison, and the moment and the free space of the first reading.
#[derive(Debug)]
struct Compared {
    since: u64,
    space: Option<Space>,
    comparison: Comparison,
}

/// Everything that the page can ask.
#[derive(Debug, Deserialize)]
#[serde(tag = "ask", rename_all = "lowercase", deny_unknown_fields)]
enum Question {
    /// What was read, when, and how full the drive was then.
    Drive {},
    /// How much arrived on each day. `days` has the moment at which each one starts.
    Timeline { days: Vec<i64> },
    /// The blocks for a folder. They replace those of the last map.
    Map {
        folder: Place,
        width: f64,
        height: f64,
        title: f64,
        edge: f64,
    },
    /// How much arrived in each block of this map, and in one file, if there is one. That is for a
    /// file that is too small for a block. With a kind from the answer to `lists`, also how much of
    /// that kind.
    Light {
        map: u32,
        from: i64,
        until: Option<i64>,
        file: Option<usize>,
        kind: Option<String>,
    },
    /// The two answers.
    Lists { from: i64, until: Option<i64> },
    /// What changed since the first reading, a third answer. With the number of the last map, also
    /// how much is new or grew in each of its blocks, and how much is gone from each.
    Compare { map: Option<u32> },
    /// For how long the files on the drive, and in each block of this map, have not changed.
    Age { map: u32 },
    /// Which files on the drive are marked as downloaded, and how much of each block of this map.
    Downloaded { map: u32 },
    /// More about a file or folder, and the folders that lead to it.
    Details { item: Place },
}

/// A file or folder by its position in the list, or one of the three that are not in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
enum Place {
    At(usize),
    Group(Group),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Group {
    Drive,
    Ntfs,
    Unknown,
}

impl From<Place> for Item {
    fn from(place: Place) -> Item {
        match place {
            Place::At(at) => Item::At(at),
            Place::Group(Group::Drive) => Item::Drive,
            Place::Group(Group::Ntfs) => Item::NtfsOwn,
            Place::Group(Group::Unknown) => Item::Unknown,
        }
    }
}

impl From<Item> for Place {
    fn from(item: Item) -> Place {
        match item {
            Item::At(at) => Place::At(at),
            Item::Drive => Place::Group(Group::Drive),
            Item::NtfsOwn => Place::Group(Group::Ntfs),
            Item::Unknown => Place::Group(Group::Unknown),
        }
    }
}

impl Session {
    /// `now` is when the list was finished, in the units of NTFS. `space` is from the same moment, or
    /// `None` if nobody knows it. `earlier` is a first reading of the same drive, to compare this one
    /// with. It is dropped once the comparison is made.
    pub fn new(
        listing: Listing,
        letter: char,
        now: u64,
        space: Option<Space>,
        earlier: Option<Earlier>,
    ) -> Session {
        let compared = earlier.map(|earlier| Compared {
            since: earlier.now,
            space: earlier.space,
            comparison: compare(&earlier.before, &listing),
        });
        Session {
            view: View::new(listing),
            letter,
            now,
            space,
            map: None,
            maps: 0,
            compared,
        }
    }

    /// Keeps what a comparison with the next reading of this drive needs. After this, the session
    /// can be dropped, and with it the whole list.
    pub fn keep(&self) -> Earlier {
        Earlier {
            before: Before::new(self.view.listing()),
            now: self.now,
            space: self.space,
        }
    }

    pub fn letter(&self) -> char {
        self.letter
    }

    /// Always gives an answer in JSON, also to a question that makes no sense.
    pub fn ask(&mut self, question: &str) -> String {
        let answer = if question.len() > MAX_QUESTION {
            Err("The question is too long.".into())
        } else {
            serde_json::from_str(question)
                .map_err(|error| format!("The question can't be read: {error}."))
                .and_then(|question| self.answer(question))
        };
        answer.unwrap_or_else(|error| text(&serde_json::json!({ "error": error })))
    }

    /// The path of a file or folder in the list, for Explorer. `None` if there is none, or if the path
    /// would lead Windows to something else: NTFS allows names that Windows reads differently.
    pub fn path_for_explorer(&self, at: usize) -> Option<String> {
        let entries = &self.view.listing().entries;
        let mut parts = Vec::new();
        let mut entry = entries.get(at)?;
        // The listing has no folder that is inside itself, so this ends.
        while entry.reference.record != ROOT {
            let name = entry.names.first()?;
            parts.push(Some(&*name.text).filter(|text| is_normal(text))?);
            entry = entries.get(name.parent?)?;
        }
        parts.reverse();
        Some(format!(r"{}:\{}", self.letter, parts.join(r"\")))
    }

    fn answer(&mut self, question: Question) -> Result<String, String> {
        match question {
            Question::Drive {} => {
                let since = self.compared.as_ref().map(|compared| compared.since);
                let drive = answer::drive(&self.view, self.letter, self.now, self.space, since);
                Ok(ok(&drive))
            }
            Question::Timeline { days } => {
                if days.len() > MAX_DAYS {
                    return Err("There are too many days.".into());
                }
                let days: Vec<u64> = days.into_iter().map(from_milliseconds).collect();
                Ok(ok(&answer::timeline(&self.view, &days, self.now)))
            }
            Question::Map {
                folder,
                width,
                height,
                title,
                edge,
            } => {
                let canvas = Canvas {
                    width,
                    height,
                    title,
                    edge,
                };
                let layout = self.view.layout(folder.into(), canvas);
                let layout = layout.ok_or("There is no such folder.")?;
                self.maps = self.maps.wrapping_add(1);
                let answer = ok(&answer::map(&self.view, &layout, self.maps));
                self.map = Some((self.maps, layout));
                Ok(answer)
            }
            Question::Light {
                map,
                from,
                until,
                file,
                kind,
            } => {
                let layout = self.layout(map)?;
                let period = self.period(from, until);
                let file = match file {
                    Some(at) => Some(
                        self.view
                            .light_of(at, period)
                            .ok_or("There is no such file.")?,
                    ),
                    None => None,
                };
                let kind = match kind {
                    Some(words) => {
                        let mut all = Category::ALL.into_iter();
                        let found = all.find(|kind| kind.words() == words);
                        Some(found.ok_or("There is no such kind.")?)
                    }
                    None => None,
                };
                Ok(ok(&answer::light(&self.view, layout, period, file, kind)))
            }
            Question::Lists { from, until } => {
                let period = self.period(from, until);
                Ok(ok(&answer::lists(&self.view, period)))
            }
            Question::Compare { map } => {
                let compared = self.compared.as_ref();
                let compared = compared.ok_or("There is no first reading to compare with.")?;
                let layout = match map {
                    Some(map) => Some(self.layout(map)?),
                    None => None,
                };
                let changes = answer::Changes {
                    since: compared.since,
                    before: compared.space,
                    now: self.space,
                    comparison: &compared.comparison,
                };
                Ok(ok(&answer::compare(&self.view, &changes, layout)))
            }
            Question::Age { map } => {
                let layout = self.layout(map)?;
                Ok(ok(&answer::age(&self.view, layout, self.now)))
            }
            Question::Downloaded { map } => {
                let layout = self.layout(map)?;
                Ok(ok(&answer::downloaded(&self.view, layout)))
            }
            Question::Details { item } => {
                let details = self.view.details(item.into());
                let details = details.ok_or("There is no such file or folder.")?;
                Ok(ok(&answer::details(
                    &self.view,
                    item.into(),
                    details,
                    self.now,
                )))
            }
        }
    }

    /// Only the last map is kept, and `map` must be its number.
    fn layout(&self, map: u32) -> Result<&Layout, String> {
        let layout = self.map.as_ref().filter(|(number, _)| *number == map);
        Ok(&layout.ok_or("This is not the last map.")?.1)
    }

    /// `until` does not belong to the period, so that two days next to each other share no file.
    /// Without it, the period goes on until now.
    fn period(&self, from: i64, until: Option<i64>) -> Period {
        let now = self.now;
        let until = until.map_or(now, |until| from_milliseconds(until).saturating_sub(1));
        Period {
            from: from_milliseconds(from),
            until,
            now,
        }
    }
}

/// Whether Windows takes this name as it is.
fn is_normal(name: &str) -> bool {
    let is_special = |c: char| c < ' ' || r#"<>:"/\|?*"#.contains(c);
    !name.is_empty() && !name.contains(is_special) && !name.ends_with(['.', ' '])
}

fn ok(answer: &impl Serialize) -> String {
    #[derive(Serialize)]
    struct Ok<'a, T> {
        ok: &'a T,
    }
    text(&Ok { ok: answer })
}

fn text(answer: &impl Serialize) -> String {
    // Only fails for maps whose keys are no text, and there are none.
    serde_json::to_string(answer).unwrap_or_else(|_| r#"{"error":"There is no answer."}"#.into())
}

/// The units of NTFS: 100 ns since 1601.
pub fn from_milliseconds(date: i64) -> u64 {
    let since_1601 = date.saturating_add(MILLISECONDS_TO_1970);
    u64::try_from(since_1601)
        .unwrap_or(0)
        .saturating_mul(10_000)
}

fn to_milliseconds(date: u64) -> i64 {
    let since_1601 = i64::try_from(date / 10_000).unwrap_or(i64::MAX);
    since_1601 - MILLISECONDS_TO_1970
}
