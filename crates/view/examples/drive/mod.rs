//! A made-up drive for measuring. ui/bridge/examples/speed.rs has the same one.

use whatfilled_ntfs::{Entry, FileReference, Listing, Name};

const ENTRIES: usize = 2_000_000;
pub const DAY: u64 = 24 * 36_000_000_000;
/// Five years.
pub const DAYS: u64 = 1826;
/// Some of each kind, and as many that are not clear.
const ENDINGS: [&str; 8] = [".dll", ".exe", ".jpg", ".mp4", ".zip", ".dat", ".json", ""];

/// One folder for about eight files, up to ten deep, as on a normal drive.
pub fn drive() -> Listing {
    let mut number = 1_u64;
    let mut random = |below: u64| {
        number = number
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (number >> 33) % below
    };
    let mut folders: Vec<(usize, u8)> = vec![(0, 0)];
    let mut entries = Vec::with_capacity(ENTRIES);
    for at in 0..ENTRIES {
        let is_directory = at % 8 == 0;
        // Files are mostly near others that were made at the same time.
        let recent = folders.len().saturating_sub(5000) as u64;
        let pick = if random(10) == 0 {
            random(folders.len() as u64)
        } else {
            recent + random(folders.len() as u64 - recent)
        };
        let (parent, depth) = folders[pick as usize];
        let parent = (at > 0).then_some(parent);
        if is_directory && at > 0 && depth < 10 {
            folders.push((at, depth + 1));
        }
        let date = random(DAYS) * DAY + random(86_400) * 10_000_000;
        let on_disk = match random(1000) {
            0 => 50 << 20,
            1..100 => random(4 << 20),
            _ => random(64 << 10),
        };
        entries.push(Entry {
            reference: FileReference {
                record: if at == 0 { 5 } else { 100 + at as u64 },
                sequence: 1,
            },
            is_directory,
            created: date,
            modified: date,
            names: [Name {
                text: format!("a normal name {at}{}", ENDINGS[random(8) as usize]).into(),
                created: date,
                parent,
            }]
            .into(),
            size: on_disk,
            on_disk: if is_directory { 0 } else { on_disk },
            alternate_streams: Box::default(),
        });
    }
    Listing {
        entries,
        unreadable: Vec::new(),
    }
}
