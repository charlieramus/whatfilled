//! The answers, in the form that the page gets them.

use std::cmp::Reverse;

use serde::Serialize;
use whatfilled_arrivals::{
    Age, Category, Change, Comparison, Period, Sum, Where, arrived_on, is_marked, label, label_of,
};
use whatfilled_view::{self as view, Details, Item, Kind, Layout, Rect, View};

use crate::{Place, Space, to_milliseconds};

/// The most places and files in each list. Nobody reads more, and there can be millions.
const LONGEST_LIST: usize = 100;
/// Only blocks of at least this size, in pixels, have room for a name.
const ROOM_FOR_NAME: (f64, f64) = (32.0, 12.0);

#[derive(Serialize)]
pub struct Amount {
    files: u64,
    bytes: u64,
}

impl From<Sum> for Amount {
    fn from(sum: Sum) -> Amount {
        Amount {
            files: sum.files,
            bytes: sum.bytes,
        }
    }
}

#[derive(Serialize)]
pub struct Drive {
    letter: char,
    now: i64,
    /// `None` if it is not known. The free space and all files are less than the drive, because
    /// folders and NTFS's own bookkeeping take space too.
    space: Option<Space>,
    /// All files.
    total: Amount,
    /// When the first file arrived. `None` if there are no files.
    first: Option<i64>,
    /// Records that could not be read. Their files are missing.
    unreadable: usize,
    /// When the first reading of this drive was, if this is a second one that was compared with it.
    since: Option<i64>,
}

pub fn drive(
    view: &View,
    letter: char,
    now: u64,
    space: Option<Space>,
    since: Option<u64>,
) -> Drive {
    let files = view
        .listing()
        .entries
        .iter()
        .filter(|entry| !entry.is_directory);
    let total = view.details(Item::Drive).map(|details| details.sum);
    Drive {
        letter,
        now: to_milliseconds(now),
        space,
        total: total.unwrap_or_default().into(),
        first: files.map(arrived_on).min().map(to_milliseconds),
        unreadable: view.listing().unreadable.len(),
        since: since.map(to_milliseconds),
    }
}

#[derive(Serialize)]
pub struct Timeline {
    earlier: Amount,
    days: Vec<Amount>,
}

pub fn timeline(view: &View, days: &[u64], now: u64) -> Timeline {
    let timeline = view.timeline(days, now);
    Timeline {
        earlier: timeline.earlier.into(),
        days: timeline.days.into_iter().map(Amount::from).collect(),
    }
}

#[derive(Serialize)]
pub struct Map<'a> {
    /// For questions about the light of this map.
    map: u32,
    blocks: Vec<Block<'a>>,
}

#[derive(Serialize)]
struct Block<'a> {
    /// `None` for many small files and folders together.
    item: Option<Place>,
    is_folder: bool,
    /// Left out if there is no room for it, and for what has no name.
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    /// If this block is a chain of folders with nothing else in them: the names of those that lead to
    /// this one, from the top down. Left out as the name is.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    chain: Vec<&'a str>,
    /// The folder's number in this list.
    inside: Option<usize>,
    /// Left, top, width and height, in pixels.
    rect: [f64; 4],
    /// How thick its edge is, in pixels: less from folder to folder. The page draws its lines by it.
    edge: f64,
    /// The height for the name above the blocks inside. Left out if there is no room for one.
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<f64>,
    #[serde(flatten)]
    sum: Amount,
}

pub fn map<'a>(view: &'a View, layout: &Layout, number: u32) -> Map<'a> {
    let blocks = layout.blocks.iter().map(|block| {
        let item = match block.kind {
            Kind::File(at) => Some(Item::At(at)),
            Kind::Folder(item) => Some(item),
            Kind::Small => None,
        };
        let Rect {
            x,
            y,
            width,
            height,
        } = block.rect;
        // More digits can't be seen, and would double the size of the answer.
        let short = |length: f64| (length * 100.0).round() / 100.0;
        let has_room = width >= ROOM_FOR_NAME.0 && height >= ROOM_FOR_NAME.1;
        Block {
            item: item.map(Place::from),
            is_folder: matches!(block.kind, Kind::Folder(_)),
            name: item.filter(|_| has_room).and_then(|item| name(view, item)),
            chain: (block.chain.iter().filter(|_| has_room))
                .filter_map(|&item| name(view, item))
                .collect(),
            inside: block.inside,
            rect: [x, y, width, height].map(short),
            edge: short(block.edge),
            title: (block.title > 0.0).then(|| short(block.title)),
            sum: block.sum.into(),
        }
    });
    Map {
        map: number,
        blocks: blocks.collect(),
    }
}

fn name(view: &View, item: Item) -> Option<&str> {
    let Item::At(at) = item else { return None };
    let entry = view.listing().entries.get(at)?;
    entry.names.first().map(|name| &*name.text)
}

#[derive(Serialize)]
pub struct Light {
    /// On the whole drive, also if the map shows only a part of it.
    total: Amount,
    /// In what the map shows.
    here: Amount,
    /// The bytes that arrived in each block, in the order of the map.
    arrived: Vec<u64>,
    /// The blocks with a large file that may have grown. How much can't be known.
    may_have_grown: Vec<usize>,
    /// Only if it was asked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<FileLight>,
    /// Only if it was asked for. A part of the numbers above, and nothing to add to them.
    #[serde(skip_serializing_if = "Option::is_none")]
    of_kind: Option<KindLight>,
}

#[derive(Serialize)]
struct KindLight {
    /// On the whole drive.
    total: Amount,
    /// The bytes in each block, in the order of the map.
    arrived: Vec<u64>,
}

#[derive(Serialize)]
struct FileLight {
    arrived: Amount,
    may_have_grown: bool,
}

pub fn light(
    view: &View,
    layout: &Layout,
    period: Period,
    file: Option<view::Light>,
    kind: Option<Category>,
) -> Light {
    let lights = view.light(layout, period);
    let marked = lights
        .iter()
        .enumerate()
        .filter(|(_, light)| light.may_have_grown);
    Light {
        total: view.total(period).into(),
        here: lights
            .first()
            .map(|light| light.arrived)
            .unwrap_or_default()
            .into(),
        arrived: lights.iter().map(|light| light.arrived.bytes).collect(),
        may_have_grown: marked.map(|(at, _)| at).collect(),
        file: file.map(|light| FileLight {
            arrived: light.arrived.into(),
            may_have_grown: light.may_have_grown,
        }),
        of_kind: kind.map(|kind| {
            let (total, blocks) = view.light_of_category(layout, period, kind);
            KindLight {
                total: total.into(),
                arrived: blocks.into_iter().map(|sum| sum.bytes).collect(),
            }
        }),
    }
}

/// For how long the files have not changed. Not a third answer about what filled the drive, and it
/// has no period.
#[derive(Serialize)]
pub struct Ages {
    /// On the whole drive, from the newest step to the oldest, and what is unknown last. All of them
    /// are here, also those with no files, and together they are all files.
    steps: Vec<Step>,
    /// The bytes of each step in each block, in the order of the map. Together, they are exactly the
    /// bytes of the block.
    blocks: Vec<[u64; 6]>,
}

#[derive(Serialize)]
struct Step {
    /// In the words that the page shows.
    age: &'static str,
    #[serde(flatten)]
    sum: Amount,
}

pub fn age(view: &View, layout: &Layout, now: u64) -> Ages {
    let (total, blocks) = view.ages(layout, now);
    let steps = Age::ALL.into_iter().zip(total.0).map(|(age, sum)| Step {
        age: age.words(),
        sum: sum.into(),
    });
    Ages {
        steps: steps.collect(),
        blocks,
    }
}

/// The files with the mark of a download, whenever they arrived. That is at least this much: many
/// programs set no mark, and it can be removed.
#[derive(Serialize)]
pub struct Downloaded {
    /// On the whole drive.
    total: Amount,
    files: Vec<ArrivedFile>,
    /// The files that are not in the list.
    other_files: Amount,
    /// The bytes with the mark in each block, in the order of the map.
    blocks: Vec<u64>,
}

pub fn downloaded(view: &View, layout: &Layout) -> Downloaded {
    let (found, blocks) = view.downloaded(layout);
    let (files, others) = largest(view, &found.files, found.total);
    Downloaded {
        total: found.total.into(),
        files,
        other_files: others.into(),
        blocks: blocks.into_iter().map(|sum| sum.bytes).collect(),
    }
}

/// The first of these files, for a list, and how much the others are. `files` starts with the largest,
/// and `total` is all of them.
fn largest(view: &View, files: &[usize], total: Sum) -> (Vec<ArrivedFile>, Sum) {
    let mut others = total;
    let largest = files.iter().take(LONGEST_LIST).filter_map(|&at| {
        let file = view.listing().entries.get(at)?;
        others.files = others.files.saturating_sub(1);
        others.bytes = others.bytes.saturating_sub(file.on_disk);
        Some(ArrivedFile {
            item: Place::At(at),
            path: view.listing().paths(file).next().unwrap_or_default(),
            label: label_of(view.listing(), at),
            bytes: file.on_disk,
            arrived: to_milliseconds(arrived_on(file)),
        })
    });
    let largest = largest.collect();
    (largest, others)
}

/// The two answers. They are never added up.
#[derive(Serialize)]
pub struct Lists {
    arrived: Arrived,
    may_have_grown: Grown,
    unreadable: usize,
}

#[derive(Serialize)]
struct Arrived {
    total: Amount,
    /// What kind of files these are. Together they are exactly the total.
    kinds: Vec<ArrivedKind>,
    places: Vec<ArrivedPlace>,
    /// What is in places that are not in the list, and how many those are.
    others: Amount,
    other_places: usize,
    /// The largest files of the same total: another view of it, and nothing to add to the places.
    files: Vec<ArrivedFile>,
    /// The files that are not in the list.
    other_files: Amount,
    in_future: Amount,
}

#[derive(Serialize)]
struct ArrivedKind {
    /// In the words that the page shows.
    kind: &'static str,
    #[serde(flatten)]
    sum: Amount,
}

/// The largest first, but what is not clear always last. Without those that have no files.
fn kinds(view: &View, period: Period) -> Vec<ArrivedKind> {
    let mut kinds = view.by_category(period).to_vec();
    kinds.retain(|(_, sum)| sum.files > 0);
    kinds.sort_by_key(|&(kind, sum)| (kind == Category::Other, Reverse(sum.bytes)));
    let kinds = kinds.into_iter().map(|(kind, sum)| ArrivedKind {
        kind: kind.words(),
        sum: sum.into(),
    });
    kinds.collect()
}

#[derive(Serialize)]
struct ArrivedFile {
    item: Place,
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<&'static str>,
    bytes: u64,
    arrived: i64,
}

#[derive(Serialize)]
struct ArrivedPlace {
    /// `in`, `elsewhere` in that folder, `ntfs` or `unknown`.
    kind: &'static str,
    /// What the map shows for it: the file or folder, or the group.
    item: Place,
    path: String,
    /// What it is, for well-known places only.
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<&'static str>,
    #[serde(flatten)]
    sum: Amount,
    /// Most of it arrived between these two dates.
    mostly: [i64; 2],
}

#[derive(Serialize)]
struct Grown {
    /// There is no total, because that would look like an amount of growth.
    files: Vec<GrownFile>,
    others: usize,
    in_future: usize,
}

#[derive(Serialize)]
struct GrownFile {
    item: Place,
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<&'static str>,
    /// The full size.
    bytes: u64,
    modified: i64,
}

pub fn lists(view: &View, period: Period) -> Lists {
    let arrived = view.arrived(period);
    let grown = view.may_have_grown(period);

    let others = arrived.places.get(LONGEST_LIST..).unwrap_or_default();
    let sum = others.iter().fold(Sum::default(), |sum, place| Sum {
        files: sum.files.saturating_add(place.sum.files),
        bytes: sum.bytes.saturating_add(place.sum.bytes),
    });
    let other_places = others.len();
    let places = arrived.places.into_iter().take(LONGEST_LIST).map(|place| {
        let label = place.at.and_then(|at| label_of(view.listing(), at));
        let (kind, path, group) = match place.location {
            Where::In(path) => ("in", path, Item::Unknown),
            Where::ElsewhereIn(path) => ("elsewhere", path, Item::Unknown),
            Where::NtfsOwn => ("ntfs", String::new(), Item::NtfsOwn),
            Where::Unknown => ("unknown", String::new(), Item::Unknown),
        };
        ArrivedPlace {
            kind,
            item: place.at.map_or(group, Item::At).into(),
            path,
            label,
            sum: place.sum.into(),
            mostly: [place.mostly.0, place.mostly.1].map(to_milliseconds),
        }
    });
    let (largest, other_files) = largest(view, &arrived.files, arrived.total);
    let files = grown.files.iter().take(LONGEST_LIST).filter_map(|&at| {
        let file = view.listing().entries.get(at)?;
        Some(GrownFile {
            item: Place::At(at),
            path: view.listing().paths(file).next().unwrap_or_default(),
            label: label_of(view.listing(), at),
            bytes: file.on_disk,
            modified: to_milliseconds(file.modified),
        })
    });
    Lists {
        arrived: Arrived {
            total: arrived.total.into(),
            kinds: kinds(view, period),
            places: places.collect(),
            others: sum.into(),
            other_places,
            files: largest,
            other_files: other_files.into(),
            in_future: arrived.in_future.into(),
        },
        may_have_grown: Grown {
            files: files.collect(),
            others: grown.files.len().saturating_sub(LONGEST_LIST),
            in_future: grown.in_future,
        },
        unreadable: arrived.unreadable,
    }
}

#[derive(Serialize)]
pub struct Info<'a> {
    item: Place,
    is_folder: bool,
    /// What it is in, from the drive down, for the trail above the map.
    folders: Vec<Folder<'a>>,
    /// One for each name of the file, without a drive letter.
    paths: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<&'static str>,
    /// What kind of file it is. Left out for folders.
    #[serde(skip_serializing_if = "Option::is_none")]
    kind: Option<&'static str>,
    /// For how long it has not changed. Left out for folders.
    #[serde(skip_serializing_if = "Option::is_none")]
    age: Option<&'static str>,
    /// Whether it has the mark of a download. Left out for folders.
    #[serde(skip_serializing_if = "Option::is_none")]
    is_marked: Option<bool>,
    #[serde(flatten)]
    sum: Amount,
    arrived: Option<i64>,
    modified: Option<i64>,
}

#[derive(Serialize)]
struct Folder<'a> {
    item: Place,
    /// Left out for what has no name: the drive and the two groups.
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    /// Whether it has nothing else in it than the next one, so that nobody has to stop there on the
    /// way up. Left out if not.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    leads_on: bool,
}

pub fn details(view: &View, item: Item, details: Details, now: u64) -> Info<'_> {
    let folders = details.folders.into_iter().map(|folder| Folder {
        item: folder.into(),
        name: name(view, folder),
        leads_on: view.only_leads_on(folder),
    });
    let kind = match item {
        Item::At(at) => view.category(at).map(Category::words),
        _ => None,
    };
    let file = match item {
        Item::At(at) => view.listing().entries.get(at),
        _ => None,
    };
    let file = file.filter(|entry| !entry.is_directory);
    Info {
        folders: folders.collect(),
        kind,
        age: file.map(|file| Age::of(file, now).words()),
        is_marked: file.map(is_marked),
        item: item.into(),
        is_folder: details.is_folder,
        label: details.paths.iter().find_map(|path| label(path)),
        paths: details.paths,
        sum: details.sum.into(),
        arrived: details.dates.map(|dates| to_milliseconds(dates.arrived)),
        modified: details.dates.map(|dates| to_milliseconds(dates.modified)),
    }
}

/// What a comparison needs from the session.
pub struct Changes<'a> {
    pub since: u64,
    /// How full the drive was at the first reading, and now.
    pub before: Option<Space>,
    pub now: Option<Space>,
    pub comparison: &'a Comparison,
}

/// What changed since the first reading: a third answer, never added to the other two. Its four
/// parts are never added up either.
#[derive(Serialize)]
pub struct Compared {
    /// When the first reading was.
    since: i64,
    /// How full the drive was then, and now. `None` if it is not known.
    space: [Option<Space>; 2],
    new: ChangeList,
    grew: ChangeList,
    shrank: ChangeList,
    gone: GoneList,
    /// Files in records that could not be read in one of the two readings.
    unknown: usize,
    /// Only if a map was given: how much is new or grew in each block, in the order of the map.
    #[serde(skip_serializing_if = "Option::is_none")]
    blocks: Option<Vec<u64>>,
    /// Only with `blocks`: how much is gone from each block itself, and not from one inside it. It goes
    /// to the innermost block of the folder that a file was in, or of the nearest one still there. What
    /// is gone takes no space, so this is never a part of the block's bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    gone_blocks: Option<Vec<u64>>,
}

#[derive(Serialize)]
struct ChangeList {
    total: Amount,
    files: Vec<ChangedFile>,
    /// The files that are not in the list.
    others: Amount,
}

#[derive(Serialize)]
struct ChangedFile {
    item: Place,
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<&'static str>,
    /// How much is new, or how much more or less there is than before.
    bytes: u64,
    /// What it takes now.
    size: u64,
}

#[derive(Serialize)]
struct GoneList {
    total: Amount,
    /// The largest that are known by name, those of 1 MB or more.
    files: Vec<GoneFile>,
    /// The files that are not in that list, also the small ones.
    other_files: Amount,
    /// The same total by folder: another view of it, and nothing to add to the files.
    folders: Vec<GoneFolder>,
    /// What is in folders that are not in the list.
    others: Amount,
}

/// It has no `item`, because it is not in the list that the map shows.
#[derive(Serialize)]
struct GoneFile {
    /// The folder it was in, or the nearest one above it that is still there. `None` if not even the
    /// top folder is there.
    folder: Option<Place>,
    /// Where it was at the first reading.
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<&'static str>,
    bytes: u64,
}

#[derive(Serialize)]
struct GoneFolder {
    /// The folder, or the nearest one above it that is still there. `None` if not even the top
    /// folder is there.
    item: Option<Place>,
    /// Empty for the top folder.
    path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<&'static str>,
    #[serde(flatten)]
    sum: Amount,
}

pub fn compare(view: &View, changes: &Changes<'_>, layout: Option<&Layout>) -> Compared {
    let comparison = changes.comparison;
    let list = |changes: &whatfilled_arrivals::Changes| {
        let mut others = changes.total;
        let files = changes
            .files
            .iter()
            .take(LONGEST_LIST)
            .filter_map(|change| {
                let file = view.listing().entries.get(change.at)?;
                others.files = others.files.saturating_sub(1);
                others.bytes = others.bytes.saturating_sub(change.bytes);
                Some(ChangedFile {
                    item: Place::At(change.at),
                    path: view.listing().paths(file).next().unwrap_or_default(),
                    label: label_of(view.listing(), change.at),
                    bytes: change.bytes,
                    size: file.on_disk,
                })
            });
        let files = files.collect();
        ChangeList {
            total: changes.total.into(),
            files,
            others: others.into(),
        }
    };
    let gone = &comparison.gone;
    let mut other_files = gone.total;
    let files = gone.files.iter().take(LONGEST_LIST).map(|file| {
        other_files.files = other_files.files.saturating_sub(1);
        other_files.bytes = other_files.bytes.saturating_sub(file.bytes);
        let path = gone.path(file);
        GoneFile {
            folder: file.at.map(|at| view.item(at).into()),
            label: label(&path),
            path,
            bytes: file.bytes,
        }
    });
    let files = files.collect();
    let mut others = gone.total;
    let folders = gone.folders.iter().take(LONGEST_LIST).map(|folder| {
        others.files = others.files.saturating_sub(folder.sum.files);
        others.bytes = others.bytes.saturating_sub(folder.sum.bytes);
        let entry = folder.at.and_then(|at| view.listing().entries.get(at));
        let path = entry.and_then(|entry| view.listing().paths(entry).next());
        GoneFolder {
            item: folder.at.map(|at| view.item(at).into()),
            path: path.unwrap_or_default(),
            label: folder.at.and_then(|at| label_of(view.listing(), at)),
            sum: folder.sum.into(),
        }
    });
    let folders = folders.collect();
    let blocks = layout.map(|layout| {
        let grown = [&comparison.new, &comparison.grew].map(|changes| changes.files.iter());
        let files = grown.into_iter().flatten();
        let sums = view.sums_of(layout, files.map(|&Change { at, bytes }| (at, bytes)));
        sums.into_iter().map(|sum| sum.bytes).collect()
    });
    let gone_blocks = layout.map(|layout| {
        // All of them, and not only those in the list. Without any folder, it was on the drive.
        let folders = gone.folders.iter().map(|folder| {
            let item = folder.at.map_or(Item::Drive, |at| view.item(at));
            (item, folder.sum.bytes)
        });
        view.own_sums_of(layout, folders)
    });
    Compared {
        since: to_milliseconds(changes.since),
        space: [changes.before, changes.now],
        new: list(&comparison.new),
        grew: list(&comparison.grew),
        shrank: list(&comparison.shrank),
        gone: GoneList {
            total: gone.total.into(),
            files,
            other_files: other_files.into(),
            folders,
            others: others.into(),
        },
        unknown: comparison.unknown,
        blocks,
        gone_blocks,
    }
}
