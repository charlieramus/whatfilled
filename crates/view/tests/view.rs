//! The blocks and the timeline, for made-up drives.

use std::collections::{HashMap, HashSet};

use whatfilled_arrivals::{Age, Ages, Category, LARGE, Period, Sum, arrived, may_have_grown};
use whatfilled_ntfs::{AlternateStream, Entry, FileReference, Listing, Name};
use whatfilled_view::*;

const MB: u64 = 1024 * 1024;
const CANVAS: Canvas = Canvas {
    width: 1000.0,
    height: 600.0,
    title: 0.0,
    edge: 0.0,
};
const ALWAYS: Period = Period {
    from: 0,
    until: u64::MAX,
    now: u64::MAX,
};

/// Starts with only the top folder.
struct Drive(Listing);

impl Drive {
    fn new() -> Drive {
        let mut drive = Drive(Listing {
            entries: Vec::new(),
            unreadable: Vec::new(),
        });
        drive.add(5, true, ".", None, 0, 0);
        drive
    }

    fn add(
        &mut self,
        record: u64,
        is_directory: bool,
        name: &str,
        parent: Option<usize>,
        date: u64,
        on_disk: u64,
    ) -> usize {
        self.0.entries.push(Entry {
            reference: FileReference {
                record,
                sequence: 1,
            },
            is_directory,
            created: date,
            modified: date,
            names: [Name {
                text: name.into(),
                created: date,
                parent,
            }]
            .into(),
            size: on_disk,
            on_disk,
            alternate_streams: Box::default(),
        });
        self.0.entries.len() - 1
    }

    fn folder(&mut self, name: &str, parent: usize) -> usize {
        let record = 100 + self.0.entries.len() as u64;
        self.add(record, true, name, Some(parent), 0, 0)
    }

    fn file(&mut self, name: &str, parent: usize, date: u64, on_disk: u64) -> usize {
        let record = 100 + self.0.entries.len() as u64;
        self.add(record, false, name, Some(parent), date, on_disk)
    }
}

/// Always the same numbers.
struct Random(u64);

impl Random {
    fn below(&mut self, end: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) % end
    }
}

/// A drive with everything that can be on one: sizes from nothing to very large, NTFS's own files, and
/// files without a folder.
fn mixed(files: u64) -> Listing {
    let mut random = Random(1);
    let mut drive = Drive::new();
    drive.add(0, false, "$MFT", Some(0), 3, 300 * MB);
    let extend = drive.add(11, true, "$Extend", Some(0), 1, 0);
    drive.file("$UsnJrnl", extend, 7, 40 * MB);
    let lost = drive.add(90, true, "lost", None, 1, 0);
    drive.file("in a lost folder", lost, 5, 30 * MB);
    drive.add(91, false, "lost file", None, 6, 20 * MB);
    let mut folders = vec![0];
    for at in 0..files {
        let parent = folders[random.below(folders.len() as u64) as usize];
        if at % 15 == 0 {
            folders.push(drive.folder(&format!("folder {at}"), parent));
            continue;
        }
        let size = match random.below(20) {
            0 => LARGE + random.below(LARGE),
            1..5 => random.below(20 * MB),
            5..8 => 0,
            _ => random.below(64 * 1024),
        };
        let file = drive.file(&format!("file {at}"), parent, random.below(40), size);
        drive.0.entries[file].modified = random.below(40);
    }
    drive.0
}

fn periods() -> impl Iterator<Item = Period> {
    let edges = [0, 1, 7, 20, 33, 39, u64::MAX];
    edges.into_iter().flat_map(move |from| {
        edges.into_iter().flat_map(move |until| {
            [30, u64::MAX]
                .into_iter()
                .map(move |now| Period { from, until, now })
        })
    })
}

/// Everything that is true for all layouts.
fn check(layout: &Layout, canvas: Canvas) {
    let first = &layout.blocks[0];
    assert_eq!(first.inside, None);
    let side = |length: f64| if length > 0.0 { length } else { 0.0 };
    assert_eq!(first.rect.width, side(canvas.width));
    assert_eq!(first.rect.height, side(canvas.height));
    let mut inside = vec![Vec::new(); layout.blocks.len()];
    for (at, block) in layout.blocks.iter().enumerate().skip(1) {
        let folder = block.inside.expect("only the first has none");
        assert!(folder < at);
        inside[folder].push(block);
    }
    for (folder, inside) in layout.blocks.iter().zip(inside) {
        if inside.is_empty() {
            continue;
        }
        assert!(matches!(folder.kind, Kind::Folder(_)));
        let bytes: u128 = inside.iter().map(|block| u128::from(block.sum.bytes)).sum();
        if folder.sum.bytes < u64::MAX {
            assert_eq!(bytes, u128::from(folder.sum.bytes));
        }
        let files: u64 = inside.iter().map(|block| block.sum.files).sum();
        assert!(files <= folder.sum.files); // Empty files may have no block.

        let outer = folder.rect;
        let near = 1e-6;
        for (at, block) in inside.iter().enumerate() {
            let rect = block.rect;
            assert!(rect.width >= 0.0 && rect.height >= 0.0, "{rect:?}");
            assert!(rect.x >= outer.x - near && rect.y >= outer.y - near);
            assert!(rect.x + rect.width <= outer.x + outer.width + near);
            assert!(rect.y + rect.height <= outer.y + outer.height + near);
            for other in inside.iter().skip(at + 1) {
                let other = other.rect;
                let wide = (rect.x + rect.width).min(other.x + other.width) - rect.x.max(other.x);
                let high = (rect.y + rect.height).min(other.y + other.height) - rect.y.max(other.y);
                assert!(wide <= near || high <= near, "{rect:?} {other:?}");
            }
        }
        if canvas.edge == 0.0 && canvas.title == 0.0 {
            let area: f64 = (inside.iter().map(|block| block.rect))
                .map(|rect| rect.width * rect.height)
                .sum();
            let whole = outer.width * outer.height;
            assert!(
                (area - whole).abs() <= whole * 1e-6 + near,
                "{area} {whole}"
            );
        }
    }
}

#[test]
fn the_sums_are_those_of_the_two_answers() {
    let view = View::new(mixed(4000));
    let layout = view.layout(Item::Drive, CANVAS).unwrap();
    check(&layout, CANVAS);
    assert!(layout.blocks.len() > 100);
    assert_eq!(
        layout.blocks[0].sum.bytes,
        view.listing().total_on_disk(),
        "the whole drive"
    );
    let entries = &view.listing().entries;
    for period in periods() {
        let (arrived, grown) = (
            arrived(view.listing(), period),
            may_have_grown(view.listing(), period),
        );
        assert_eq!(view.total(period), arrived.total, "{period:?}");
        assert_eq!(view.arrived(period).files, arrived.files);
        assert_eq!(view.may_have_grown(period).files, grown.files);

        let lights = view.light(&layout, period);
        assert_eq!(lights.len(), layout.blocks.len());
        assert_eq!(lights[0].arrived, arrived.total, "{period:?}");
        assert_eq!(lights[0].may_have_grown, !grown.files.is_empty());
        // What is in each block, added up.
        let mut inside = vec![(0, false, false); layout.blocks.len()];
        for (block, light) in layout.blocks.iter().zip(&lights).skip(1) {
            let (bytes, marked, any) = &mut inside[block.inside.unwrap()];
            *bytes += light.arrived.bytes;
            *marked |= light.may_have_grown;
            *any = true;
        }
        let arrived: HashSet<_> = arrived.files.into_iter().collect();
        for ((block, light), (bytes, marked, any)) in layout.blocks.iter().zip(&lights).zip(inside)
        {
            assert!(light.arrived.bytes <= block.sum.bytes);
            assert!(light.arrived.files <= block.sum.files);
            if any {
                assert_eq!(bytes, light.arrived.bytes, "{period:?}");
                assert_eq!(marked, light.may_have_grown);
            }
            if let Kind::File(file) = block.kind {
                assert_eq!(block.sum.bytes, entries[file].on_disk);
                assert_eq!(light.arrived.files == 1, arrived.contains(&file));
                assert_eq!(light.may_have_grown, grown.files.contains(&file));
            }
        }
    }
}

#[test]
fn one_kind_is_lit_alone() {
    let mut listing = mixed(1500);
    let endings = ["mp4", "JPG", "flac", "pdf", "zip", "dll", "vhdx", "unclear"];
    for (at, entry) in listing.entries.iter_mut().enumerate() {
        if !entry.is_directory {
            entry.names[0].text = format!("{at}.{}", endings[at % 7]).into();
        }
    }
    // None of them is a virtual disk, except for one.
    let one = listing.entries.iter().position(|entry| !entry.is_directory);
    listing.entries[one.unwrap()].names[0].text = "only.vhdx".into();
    let view = View::new(listing);
    let layout = view.layout(Item::Drive, CANVAS).unwrap();
    let entries = &view.listing().entries;
    let folders: Vec<Vec<Item>> = (0..entries.len())
        .map(|at| view.details(Item::At(at)).unwrap().folders)
        .collect();
    let (mut with_nothing, mut with_most) = (0, 0);
    for period in periods() {
        let all = view.light(&layout, period);
        let files = arrived(view.listing(), period).files;
        with_most += usize::from(files.len() * 2 > entries.len());
        let mut added = vec![(0, 0); layout.blocks.len()];
        for category in Category::ALL {
            // Counted plainly, file by file, for each file and for every folder that it is in.
            let mut expected: HashMap<Item, Sum> = HashMap::new();
            let is_of_kind = |at: &&usize| Category::of(&entries[**at]) == category;
            for &at in files.iter().filter(is_of_kind) {
                for &item in folders[at].iter().chain([&Item::At(at)]) {
                    expected.entry(item).or_default().add(entries[at].on_disk);
                }
            }
            let of = |item| expected.get(&item).copied().unwrap_or_default();
            let (total, lit) = view.light_of_category(&layout, period, category);
            assert_eq!(total, of(Item::Drive), "{period:?} {category:?}");
            assert_eq!(lit.len(), layout.blocks.len());
            for ((block, &lit), added) in layout.blocks.iter().zip(&lit).zip(&mut added) {
                match block.kind {
                    Kind::File(at) => assert_eq!(lit, of(Item::At(at))),
                    Kind::Folder(item) => assert_eq!(lit, of(item), "{period:?} {category:?}"),
                    Kind::Small => {}
                }
                *added = (added.0 + lit.files, added.1 + lit.bytes);
            }
            with_nothing += usize::from(total.files == 0 && !files.is_empty());
        }
        // Also for the blocks with many small files: all kinds together are all that arrived.
        for (light, added) in all.iter().zip(added) {
            assert_eq!((light.arrived.files, light.arrived.bytes), added);
        }
    }
    assert!(with_nothing > 10 && with_most > 5);

    // In another folder, the total is still about the whole drive.
    let folder = entries.iter().rposition(|entry| entry.is_directory);
    let layout = view.layout(Item::At(folder.unwrap()), CANVAS).unwrap();
    let (total, lit) = view.light_of_category(&layout, ALWAYS, Category::Videos);
    assert!(lit[0].bytes < total.bytes);
    assert_eq!(view.category(0), None);
    assert_eq!(view.category(usize::MAX), None);
    assert_eq!(view.category(one.unwrap()), Some(Category::VirtualDisks));
}

#[test]
fn every_folder_can_be_opened() {
    let view = View::new(mixed(1500));
    let whole = view.layout(Item::Drive, CANVAS).unwrap();
    let period = Period {
        from: 10,
        until: 20,
        now: 39,
    };
    let canvas = Canvas {
        width: 320.0,
        height: 500.0,
        title: 18.0,
        edge: 2.0,
    };
    let mut opened = 0;
    let places = view.arrived(period).files;
    for (at, entry) in view.listing().entries.iter().enumerate() {
        let layout = view.layout(Item::At(at), canvas);
        assert_eq!(layout.is_some(), entry.is_directory);
        let Some(layout) = layout else { continue };
        opened += 1;
        check(&layout, canvas);
        // Compared with the paths, which are worked out in another way.
        let path = |at: usize| {
            view.listing()
                .paths(&view.listing().entries[at])
                .next()
                .unwrap()
        };
        let folder = path(at);
        let is_inside = |file: usize| at == 0 || path(file).starts_with(&format!("{folder}\\"));
        let files = places.iter().filter(|&&file| is_inside(file));
        let light = view.light(&layout, period)[0].arrived;
        assert_eq!(light.files, files.count() as u64, "{folder}");
    }
    assert!(opened > 90);
    let groups: Vec<_> = (whole.blocks.iter())
        .filter(|block| block.inside == Some(0))
        .filter(|block| {
            matches!(
                block.kind,
                Kind::Folder(Item::NtfsOwn) | Kind::Folder(Item::Unknown)
            )
        })
        .map(|block| (block.kind, block.sum.bytes / MB))
        .collect();
    assert_eq!(
        groups,
        [
            (Kind::Folder(Item::NtfsOwn), 340),
            (Kind::Folder(Item::Unknown), 50)
        ]
    );
    assert!(view.layout(Item::NtfsOwn, canvas).is_some());
    assert!(view.layout(Item::At(usize::MAX), canvas).is_none());
}

#[test]
fn small_files_are_put_together() {
    let mut drive = Drive::new();
    let folder = drive.folder("folder", 0);
    let large = drive.file("large", folder, 1, 1000 * MB);
    for at in 0..500 {
        drive.file(&format!("small {at}"), folder, at, 1024);
    }
    let one = drive.folder("with one", 0);
    let only = drive.file("only", one, 1, 10);
    let view = View::new(drive.0);
    let layout = view.layout(Item::At(folder), CANVAS).unwrap();
    let kinds: Vec<_> = layout.blocks.iter().map(|block| block.kind).collect();
    let folder = Kind::Folder(Item::At(folder));
    assert_eq!(kinds, [folder, Kind::File(large), Kind::Small]);
    let small = layout.blocks[2].sum;
    assert_eq!(
        small,
        Sum {
            files: 500,
            bytes: 500 * 1024
        }
    );
    let period = Period {
        from: 100,
        until: 199,
        now: 1000,
    };
    assert_eq!(view.light(&layout, period)[2].arrived.files, 100);

    // A single one is shown as what it is.
    let layout = view.layout(Item::At(one), CANVAS).unwrap();
    assert_eq!(layout.blocks[1].kind, Kind::File(only));
    let layout = view.layout(Item::Drive, CANVAS).unwrap();
    let folders = layout.blocks.iter().filter(|block| block.inside == Some(0));
    let kinds: Vec<_> = folders.map(|block| block.kind).collect();
    assert_eq!(kinds, [folder, Kind::Folder(Item::At(one))]);
}

#[test]
fn days_of_the_timeline() {
    let mut drive = Drive::new();
    for (date, bytes) in [
        (0, 1),
        (99, 2),
        (100, 4),
        (199, 8),
        (200, 16),
        (350, 32),
        (351, 64),
    ] {
        drive.file("a", 0, date, bytes);
    }
    let view = View::new(drive.0);
    let sum = |files, bytes| Sum { files, bytes };
    let timeline = view.timeline(&[100, 200, 300], 350);
    assert_eq!(timeline.earlier, sum(2, 3));
    assert_eq!(timeline.days, [sum(2, 12), sum(1, 16), sum(1, 32)]);
    // A day can be 23 or 25 hours long, so the caller says where each one starts.
    assert_eq!(view.timeline(&[], 350).earlier, sum(6, 63));
    assert_eq!(view.timeline(&[0], 350).days, [sum(6, 63)]);
    assert_eq!(view.timeline(&[0], 350).earlier, sum(0, 0));
    // Days that make no sense give no files twice in a day, and no panic.
    let odd = view.timeline(&[300, 100, 0, 0, u64::MAX], 350);
    assert_eq!(odd.days.len(), 5);
    assert_eq!(odd.days[0], sum(0, 0));

    let view = View::new(mixed(3000));
    let days: Vec<u64> = (5..40).collect();
    for now in [0, 20, 39, u64::MAX] {
        let timeline = view.timeline(&days, now);
        let all = timeline.days.iter().chain([&timeline.earlier]);
        let files: u64 = all.map(|day| day.files).sum();
        let period = Period { now, ..ALWAYS };
        assert_eq!(files, arrived(view.listing(), period).total.files);
        for (&day, &found) in days.iter().zip(&timeline.days).take(34) {
            let period = Period {
                from: day,
                until: day,
                now,
            };
            assert_eq!(found, arrived(view.listing(), period).total, "{day}");
        }
    }
}

#[test]
fn details_of_a_block() {
    let mut drive = Drive::new();
    let one = drive.folder("one", 0);
    let two = drive.folder("two", 0);
    let file = drive.file("first", one, 7, 10);
    drive.0.entries[file].modified = 9;
    drive.0.entries[file].names = [("first", one), ("second", two)]
        .map(|(text, parent)| Name {
            text: text.into(),
            created: 8,
            parent: Some(parent),
        })
        .into();
    let view = View::new(drive.0);
    let sum = Sum {
        files: 1,
        bytes: 10,
    };
    let details = view.details(Item::At(file)).unwrap();
    assert_eq!(details.paths, [r"one\first", r"two\second"]);
    assert!(!details.is_folder);
    assert_eq!(details.sum, sum);
    let dates = details.dates.unwrap();
    assert_eq!((dates.arrived, dates.modified), (8, 9));
    assert_eq!(details.folders, [Item::Drive, Item::At(one)]);
    // It is in the folder of its first name only.
    assert_eq!(view.details(Item::At(one)).unwrap().sum, sum);
    assert_eq!(view.details(Item::At(two)).unwrap().sum, Sum::default());
    // The top folder is the drive.
    assert_eq!(view.details(Item::At(0)).unwrap().sum, sum);
    assert_eq!(view.details(Item::Drive).unwrap().sum, sum);
    assert_eq!(view.details(Item::At(99)), None);
    for drive in [Item::At(0), Item::Drive] {
        assert!(view.details(drive).unwrap().folders.is_empty());
    }
}

/// What the page does when something in a list is clicked: it opens the last folder, and looks for the
/// file there.
#[test]
fn the_folders_lead_to_everything() {
    let view = View::new(mixed(1500));
    let period = Period {
        from: 10,
        until: 25,
        now: 35,
    };
    let (mut with_block, mut small, mut without) = (0, 0, 0);
    for at in 1..view.listing().entries.len() {
        let details = view.details(Item::At(at)).unwrap();
        assert_eq!(details.folders[0], Item::Drive);
        for (level, &folder) in details.folders.iter().enumerate() {
            let above = view.details(folder).unwrap();
            assert!(above.is_folder);
            assert_eq!(above.folders, details.folders[..level]);
        }
        let folder = *details.folders.last().unwrap();
        let layout = view.layout(folder, CANVAS).unwrap();
        let find = |kind| {
            let mut blocks = layout.blocks.iter();
            blocks.position(|block| block.inside == Some(0) && block.kind == kind)
        };
        if details.is_folder {
            assert_eq!(view.light_of(at, period), None);
            assert!(view.layout(Item::At(at), CANVAS).is_some());
            continue;
        }
        let light = view.light_of(at, period).unwrap();
        if let Some(block) = find(Kind::File(at)) {
            assert_eq!(view.light(&layout, period)[block], light);
            with_block += 1;
        } else if let Some(block) = find(Kind::Small) {
            assert!(layout.blocks[block].sum.files > 1);
            small += 1;
        } else {
            assert_eq!(details.sum.bytes, 0);
            without += 1;
        }
    }
    assert!(with_block > 100 && small > 100 && without > 10);
    assert_eq!(view.light_of(usize::MAX, period), None);

    // NTFS's own files and lost ones are in the groups.
    let find = |name: &str| {
        let mut entries = view.listing().entries.iter();
        entries
            .position(|entry| &*entry.names[0].text == name)
            .unwrap()
    };
    let folders = |name| view.details(Item::At(find(name))).unwrap().folders;
    let extend = Item::At(find("$Extend"));
    assert_eq!(folders("$MFT"), [Item::Drive, Item::NtfsOwn]);
    assert_eq!(folders("$UsnJrnl"), [Item::Drive, Item::NtfsOwn, extend]);
    assert_eq!(folders("lost file"), [Item::Drive, Item::Unknown]);
    let lost = Item::At(find("lost"));
    assert_eq!(
        folders("in a lost folder"),
        [Item::Drive, Item::Unknown, lost]
    );
    for group in [Item::NtfsOwn, Item::Unknown] {
        assert_eq!(view.details(group).unwrap().folders, [Item::Drive]);
    }
}

#[test]
fn folders_thousands_deep() {
    let mut drive = Drive::new();
    let mut parent = 0;
    for _ in 0..20_000 {
        parent = drive.folder("a", parent);
        drive.file("b", parent, 1500, MB);
    }
    let view = View::new(drive.0);
    for edge in [0.0, 1.0] {
        let canvas = Canvas { edge, ..CANVAS };
        for folder in [Item::Drive, Item::At(1), Item::At(parent)] {
            let layout = view.layout(folder, canvas).unwrap();
            check(&layout, canvas);
            assert_eq!(view.light(&layout, ALWAYS)[0].arrived, layout.blocks[0].sum);
        }
    }
    // The same, with nothing beside each folder: a chain, and the file in it.
    let mut drive = Drive::new();
    let mut parent = 0;
    for _ in 0..20_000 {
        parent = drive.folder("a", parent);
    }
    drive.file("b", parent, 1500, MB);
    let view = View::new(drive.0);
    let layout = view.layout(Item::Drive, CANVAS).unwrap();
    assert_eq!(layout.blocks.len(), 3);
    assert_eq!(layout.blocks[1].chain.len(), 19_999);
    assert_eq!(view.light(&layout, ALWAYS)[0].arrived.bytes, MB);
}

/// The drive with folders inside each other, an empty file beside each if `with_empty`, and two files
/// at the end. Beside the first one is a file. Gives the folders, too.
fn chain(levels: usize, with_empty: bool) -> (Drive, Vec<Item>) {
    let mut drive = Drive::new();
    drive.file("beside", 0, 1, 10 * MB);
    let mut parent = 0;
    let mut folders = Vec::new();
    for level in 0..levels {
        parent = drive.folder(&format!("level {level}"), parent);
        folders.push(Item::At(parent));
        if with_empty {
            drive.file("empty", parent, 1, 0);
            drive.folder("empty folder", parent);
        }
    }
    drive.file("one", parent, 1, 50 * MB);
    drive.file("two", parent, 5, 30 * MB);
    (drive, folders)
}

#[test]
fn a_chain_of_folders_is_one_block() {
    let canvas = Canvas {
        title: 20.0,
        edge: 3.0,
        ..CANVAS
    };
    for (levels, with_empty) in [(1, true), (2, false), (2, true), (12, false), (12, true)] {
        let (drive, folders) = chain(levels, with_empty);
        let view = View::new(drive.0);
        let layout = view.layout(Item::Drive, canvas).unwrap();
        check(&layout, canvas);
        // The drive, the chain with its two files, and the file beside it.
        assert_eq!(layout.blocks.len(), 5, "{levels} {with_empty}");
        let (last, above) = folders.split_last().unwrap();
        let block = &layout.blocks[1];
        assert_eq!(block.kind, Kind::Folder(*last));
        assert_eq!(block.chain, above);
        assert_eq!(block.sum.bytes, 80 * MB);
        // However long it is, it has one border.
        assert_eq!((block.edge, block.title), (3.0, 20.0));
        assert!(
            layout.blocks[2..]
                .iter()
                .all(|block| block.chain.is_empty())
        );

        // Everything in the chain belongs to its block, also what is beside the way.
        for at in 2..view.listing().entries.len() {
            let sums = view.sums_of(&layout, [(at, 7)].into_iter());
            assert_eq!(sums[1].bytes, 7, "{at}");
            assert_eq!(sums[0].bytes, 7);
        }
        // An amount of a folder itself is not in the block around it.
        let amounts = above.iter().chain([last, &Item::Drive, &Item::NtfsOwn]);
        let own = view.own_sums_of(&layout, amounts.map(|&item| (item, 7)));
        assert_eq!(own, [7, 7 * levels as u64, 0, 0, 0]);
        let light = view.light(&layout, ALWAYS);
        assert_eq!(light[1].arrived, block.sum);
        let period = Period { from: 2, ..ALWAYS };
        assert_eq!(view.light(&layout, period)[1].arrived.bytes, 30 * MB);

        // Only those above the last one lead on, and each of them can be opened.
        assert!(!view.only_leads_on(Item::Drive));
        assert!(!view.only_leads_on(*last));
        for (level, &folder) in above.iter().enumerate() {
            assert!(view.only_leads_on(folder));
            let layout = view.layout(folder, canvas).unwrap();
            check(&layout, canvas);
            assert_eq!(layout.blocks[0].kind, Kind::Folder(folder));
            assert!(layout.blocks[0].chain.is_empty());
            assert_eq!(layout.blocks[1].kind, Kind::Folder(*last));
            assert_eq!(layout.blocks[1].chain, above[level + 1..]);
        }
    }

    // With anything beside the next folder, it ends there, however small that is.
    let (mut drive, folders) = chain(3, false);
    let Item::At(middle) = folders[1] else {
        panic!("it is a folder");
    };
    drive.file("tiny", middle, 1, 1);
    let view = View::new(drive.0);
    let layout = view.layout(Item::Drive, canvas).unwrap();
    assert_eq!(layout.blocks[1].kind, Kind::Folder(folders[1]));
    assert_eq!(layout.blocks[1].chain, folders[..1]);
    let next = (layout.blocks.iter()).find(|block| block.kind == Kind::Folder(folders[2]));
    assert_eq!(
        next.map(|block| (block.inside, block.chain.len())),
        Some((Some(1), 0))
    );

    // The drive is never a part of a chain, by its own name or by that of the top folder, and neither
    // is a folder with nothing in it.
    let mut drive = Drive::new();
    let only = drive.folder("only", 0);
    let next = drive.folder("next", only);
    drive.file("file", next, 1, MB);
    let empty = drive.folder("empty", 0);
    let inside = drive.folder("empty too", empty);
    let view = View::new(drive.0);
    for top in [Item::Drive, Item::At(0)] {
        let layout = view.layout(top, canvas).unwrap();
        assert_eq!(layout.blocks.len(), 3);
        assert!(layout.blocks[0].chain.is_empty());
        assert_eq!(layout.blocks[1].chain, [Item::At(only)]);
        assert!(!view.only_leads_on(top));
    }
    for folder in [
        Item::At(empty),
        Item::At(inside),
        Item::At(99),
        Item::Unknown,
    ] {
        assert!(!view.only_leads_on(folder));
    }
}

#[test]
fn a_folder_without_much_room_stays_closed() {
    let mut drive = Drive::new();
    let folder = drive.folder("folder", 0);
    for at in 0..4 {
        drive.file(&format!("{at}"), folder, 1, MB);
    }
    drive.file("beside", 0, 1, 4 * MB);
    let view = View::new(drive.0);
    // The folder has half of the map.
    for (area, blocks) in [(SMALLEST_OPEN - 1.0, 3), (SMALLEST_OPEN, 7)] {
        let canvas = Canvas {
            width: 40.0,
            height: area / 20.0,
            ..CANVAS
        };
        let layout = view.layout(Item::Drive, canvas).unwrap();
        check(&layout, canvas);
        assert_eq!(layout.blocks.len(), blocks);
        // Closed or not, all of it is there, and it can be opened.
        assert_eq!(view.light(&layout, ALWAYS)[1].arrived.bytes, 4 * MB);
        let layout = view.layout(Item::At(folder), canvas).unwrap();
        assert_eq!(layout.blocks.len(), 5);
    }
}

/// Folders inside each other, each with a file beside the next one, and one file at the end.
fn deep(levels: usize) -> (Listing, usize) {
    let mut drive = Drive::new();
    let mut parent = 0;
    for level in 0..levels {
        parent = drive.folder(&format!("level {level}"), parent);
        drive.file("beside", parent, 1, 20 * MB);
    }
    let last = drive.file("last", parent, 1, 1000 * MB);
    (drive.0, last)
}

#[test]
fn borders_shrink_with_depth() {
    let canvas = Canvas {
        width: 1200.0,
        height: 456.0,
        title: 20.0,
        edge: 3.0,
    };
    let (listing, last) = deep(12);
    let view = View::new(listing);
    let layout = view.layout(Item::Drive, canvas).unwrap();
    check(&layout, canvas);
    let mut way = vec![
        (layout.blocks.iter())
            .position(|block| block.kind == Kind::File(last))
            .expect("there is room for it"),
    ];
    while let Some(folder) = layout.blocks[way[way.len() - 1]].inside {
        way.push(folder);
    }
    way.reverse();
    let way: Vec<&Block> = way.iter().map(|&at| &layout.blocks[at]).collect();
    assert_eq!(way.len(), 14);
    // The folder that fills the map has none, and the first level has all of it.
    assert_eq!((way[0].edge, way[0].title), (0.0, 0.0));
    assert_eq!((way[1].edge, way[1].title), (3.0, 20.0));
    for pair in way[1..].windows(2) {
        assert!(pair[1].edge < pair[0].edge && pair[1].edge > 0.0);
    }
    for pair in way[1..13].windows(2) {
        assert!(pair[1].title <= pair[0].title);
    }
    // Where it is low, the deep ones have no name, so that the files keep some room.
    let low = Canvas {
        height: 150.0,
        ..canvas
    };
    let layout = view.layout(Item::Drive, low).unwrap();
    let folders = (layout.blocks.iter()).filter(|block| matches!(block.kind, Kind::Folder(_)));
    let names: Vec<bool> = folders.skip(1).map(|block| block.title > 0.0).collect();
    assert_eq!(names.len(), 12);
    assert!(names[0] && !names[11] && names.is_sorted_by(|a, b| a >= b));
    // With the same edge and name at every level, there would not even be this much.
    let Rect { width, height, .. } = way[13].rect;
    assert!(width * height > (1200.0 - 12.0 * 6.0) * (456.0 - 12.0 * 26.0));

    // In a folder of its own, everything starts again.
    let Kind::Folder(folder) = way[5].kind else {
        panic!("it is a folder");
    };
    let layout = view.layout(folder, canvas).unwrap();
    assert_eq!(layout.blocks[0].edge, 0.0);
    assert!(layout.blocks[1..].iter().any(|block| block.edge == 3.0));
    // An edge that is thinner than a hairline stays as it is, and none stays none.
    for edge in [0.0, 0.2] {
        let layout = view.layout(Item::Drive, Canvas { edge, ..canvas }).unwrap();
        assert!(layout.blocks[1..].iter().all(|block| block.edge == edge));
    }
}

#[test]
fn sizes_and_dates_that_make_no_sense() {
    let mut drive = Drive::new();
    let folder = drive.folder("folder", 0);
    for (at, date) in [0, 1, 1500, u64::MAX, u64::MAX - 1].into_iter().enumerate() {
        drive.file(&format!("{at}"), folder, date, u64::MAX);
    }
    drive.file("small", 0, 0, 1);
    drive.0.entries[folder].on_disk = 5; // Folders do not count, whatever they say.
    let view = View::new(drive.0);
    let layout = view.layout(Item::Drive, CANVAS).unwrap();
    check(&layout, CANVAS);
    assert_eq!(layout.blocks[0].sum.bytes, u64::MAX);
    assert_eq!(layout.blocks[0].sum.files, 6);
    for period in [
        ALWAYS,
        Period::since(u64::MAX, u64::MAX),
        Period::since(1500, 0),
        Period {
            from: 9,
            until: 3,
            now: 5,
        },
        Period {
            from: 1,
            until: 1500,
            now: u64::MAX,
        },
    ] {
        let light = view.light(&layout, period)[0].arrived;
        assert_eq!(light, arrived(view.listing(), period).total, "{period:?}");
        view.timeline(&[0, 1, u64::MAX, u64::MAX, 3], period.now);
    }
}

#[test]
fn canvases_that_make_no_sense() {
    let view = View::new(mixed(300));
    let odd = [0.0, -1.0, 0.5, 7.0, 1e-300, 1e300, f64::INFINITY, f64::NAN];
    for width in odd {
        for height in odd {
            for extra in odd {
                let canvas = Canvas {
                    width,
                    height,
                    title: extra,
                    edge: extra,
                };
                let layout = view.layout(Item::Drive, canvas).unwrap();
                for block in &layout.blocks {
                    let Rect {
                        x,
                        y,
                        width,
                        height,
                    } = block.rect;
                    assert!([x, y, width, height].iter().all(|side| side.is_finite()));
                    assert!(width >= 0.0 && height >= 0.0);
                    assert!(block.edge >= 0.0 && block.edge.is_finite());
                    assert!(block.title >= 0.0 && block.title.is_finite());
                }
                assert_eq!(view.light(&layout, ALWAYS).len(), layout.blocks.len());
            }
        }
    }
    let nothing = Canvas {
        width: 0.0,
        height: 0.0,
        ..CANVAS
    };
    assert_eq!(view.layout(Item::Drive, nothing).unwrap().blocks.len(), 1);
}

#[test]
fn an_empty_list() {
    let view = View::new(Listing {
        entries: Vec::new(),
        unreadable: Vec::new(),
    });
    let layout = view.layout(Item::Drive, CANVAS).unwrap();
    assert_eq!(layout.blocks.len(), 1);
    assert_eq!(view.light(&layout, ALWAYS), [Light::default()]);
    assert_eq!(view.timeline(&[1, 2], 3).days.len(), 2);
    assert_eq!(view.total(ALWAYS), Sum::default());
}

#[test]
fn the_ages_of_every_block_are_all_of_it() {
    const DAY: u64 = 24 * 3600 * 10_000_000;
    // Every date is some number of months, and some are missing or after `now`.
    let mut listing = mixed(3000);
    for entry in &mut listing.entries {
        entry.created *= 30 * DAY;
        entry.modified *= 30 * DAY;
        for name in &mut entry.names {
            name.created *= 30 * DAY;
        }
    }
    let now = 36 * 30 * DAY;
    let view = View::new(listing);
    let mut expected = Ages::default();
    let files = view.listing().entries.iter();
    for file in files.filter(|entry| !entry.is_directory) {
        expected.add(Age::of(file, now), file.on_disk);
    }
    assert!(expected.0.iter().all(|sum| sum.bytes > 0), "{expected:?}");

    let folders = view.listing().entries.iter().enumerate();
    let folders = folders.filter(|(_, entry)| entry.is_directory);
    let folders = folders.map(|(at, _)| Item::At(at)).skip(1).step_by(9);
    let groups = [Item::Drive, Item::NtfsOwn, Item::Unknown];
    for folder in groups.into_iter().chain(folders) {
        let layout = view.layout(folder, CANVAS).unwrap();
        let (total, blocks) = view.ages(&layout, now);
        // The totals are about the whole drive, whatever the map shows.
        assert_eq!(total, expected);
        assert_eq!(blocks.len(), layout.blocks.len());
        for (block, ages) in layout.blocks.iter().zip(&blocks) {
            assert_eq!(ages.iter().sum::<u64>(), block.sum.bytes, "{block:?}");
            if let Kind::File(at) = block.kind {
                let age = Age::of(&view.listing().entries[at], now) as usize;
                assert_eq!(ages[age], block.sum.bytes);
            }
        }
        if folder == Item::Drive {
            assert_eq!(blocks[0], expected.0.map(|sum| sum.bytes));
        }
    }
    // NTFS's own files count as any others do.
    let layout = view.layout(Item::NtfsOwn, CANVAS).unwrap();
    let (_, blocks) = view.ages(&layout, now);
    assert_eq!(blocks[0].iter().sum::<u64>(), 340 * MB);
}

#[test]
fn what_is_marked_as_downloaded_in_every_block() {
    let mut listing = mixed(3000);
    // Every seventh entry, also folders and NTFS's own files.
    for entry in listing.entries.iter_mut().step_by(7) {
        entry.alternate_streams = [AlternateStream {
            name: "Zone.Identifier".into(),
            size: 26,
            on_disk: 0,
        }]
        .into();
    }
    let view = View::new(listing);
    let entries = &view.listing().entries;
    let marked = |at: usize| at.is_multiple_of(7) && !entries[at].is_directory;
    let all: Vec<usize> = (0..entries.len()).filter(|&at| marked(at)).collect();
    let expected: u64 = all.iter().map(|&at| entries[at].on_disk).sum();
    for folder in [Item::Drive, Item::NtfsOwn, Item::Unknown] {
        let layout = view.layout(folder, CANVAS).unwrap();
        let (found, blocks) = view.downloaded(&layout);
        // The total is about the whole drive, whatever the map shows.
        assert_eq!(found.total.files, all.len() as u64);
        assert_eq!(found.total.bytes, expected);
        assert_eq!(blocks.len(), layout.blocks.len());
        for (block, sum) in layout.blocks.iter().zip(&blocks) {
            assert!(sum.bytes <= block.sum.bytes && sum.files <= block.sum.files);
            if let Kind::File(at) = block.kind {
                assert_eq!(sum.bytes, if marked(at) { block.sum.bytes } else { 0 });
            }
        }
        if folder == Item::Drive {
            assert_eq!(blocks[0], found.total);
        }
    }
}
