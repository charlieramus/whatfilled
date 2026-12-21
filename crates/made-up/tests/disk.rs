//! The parser and the answers, for the disks of the demo.

use whatfilled_arrivals::{
    Age, Before, Period, Where, arrived, compare, downloaded, label_of, may_have_grown,
};
use whatfilled_made_up::{DISK_SIZE, disk, disk_later};
use whatfilled_ntfs::{Listing, Volume};

const GB: u64 = 1 << 30;
const DAY: u64 = 24 * 36_000_000_000;
/// 2026-12-19, noon.
const NOW: u64 = 134_101_008_000_000_000;

const MB: u64 = 1 << 20;

fn list(now: u64) -> Listing {
    list_of(disk(now))
}

fn list_of(image: Vec<u8>) -> Listing {
    assert!(image.len() < 6 << 20, "{} bytes", image.len());
    let listing = Volume::open(image.as_slice()).unwrap().list();
    assert!(listing.unreadable.is_empty(), "{:?}", listing.unreadable);
    listing
}

#[test]
fn looks_like_a_real_disk() {
    let listing = list(NOW);
    let files = listing.entries.iter().filter(|entry| !entry.is_directory);
    let files = files.count();
    assert!((3000..6000).contains(&files), "{files} files");
    let used = listing.total_on_disk();
    assert!(used > DISK_SIZE / 2 && used < DISK_SIZE, "{} GB", used / GB);
    for entry in &listing.entries {
        // Only one camera has a clock that is wrong.
        let is_wrong = listing
            .paths(entry)
            .any(|path| path.contains(r"Action camera\"));
        assert!(entry.created <= NOW && (entry.modified > NOW) == is_wrong);
        for path in listing.paths(entry) {
            assert!(!path.contains('<'), "{path}");
        }
    }
    let two_names = listing
        .entries
        .iter()
        .filter(|entry| entry.names.len() == 2);
    assert_eq!(two_names.count(), 60);
}

#[test]
fn tells_its_story_whenever_it_is_opened() {
    for now in [NOW, NOW + 1234 * DAY + 987_654_321] {
        let listing = list(now);
        let week = Period::since(now - 7 * DAY, now);
        let arrived = arrived(&listing, week);
        let places: Vec<_> = arrived
            .places
            .iter()
            .take(3)
            .map(|place| &place.location)
            .collect();
        let inside = |path: &str| Where::In(path.into());
        assert_eq!(
            places,
            [
                &inside(r"Games\Tidewick Hollow\data"),
                &inside(r"Users\alex\Videos\From my phone"),
                &inside(r"Users\alex\Downloads\old family photos"),
            ]
        );
        // Something with a label is among the first places, so that the demo shows it without a click.
        let update = &arrived.places[3];
        let folder = r"Windows\SoftwareDistribution\Download";
        assert_eq!(update.location, inside(folder));
        let label = label_of(&listing, update.at.unwrap());
        assert_eq!(label, Some("Windows Update files"));
        let bytes_in = |part: &str| {
            let files = arrived.files.iter().map(|&at| &listing.entries[at]);
            let files = files.filter(|file| listing.paths(file).any(|path| path.contains(part)));
            files.map(|file| file.on_disk).sum::<u64>()
        };
        // One version of the app, not all eight.
        assert!((GB / 2..GB).contains(&bytes_in("Inkwren")));
        assert_eq!(arrived.in_future.files, 0);

        let grown = may_have_grown(&listing, week);
        let path = |at: &usize| listing.paths(&listing.entries[*at]).next().unwrap();
        let grown: Vec<_> = grown.files.iter().map(path).collect();
        assert_eq!(
            grown,
            [
                r"VMs\workshop.vhdx",
                "pagefile.sys",
                "hiberfil.sys",
                r"Users\alex\AppData\Local\Mail\archive.mbox"
            ]
        );
    }
}

#[test]
fn has_files_of_every_age() {
    let listing = list(NOW);
    let files = listing.entries.iter().filter(|entry| !entry.is_directory);
    let mut bytes = [0; 6];
    files.for_each(|file| bytes[Age::of(file, NOW) as usize] += file.on_disk);
    // Enough of each to be seen on the map.
    assert!(bytes.iter().all(|&bytes| bytes > 2 * GB), "{bytes:?}");
}

#[test]
fn the_unzipped_photos_keep_their_old_dates() {
    let listing = list(NOW);
    let is_photo = |path: String| path.contains("old family photos\\");
    let photos: Vec<_> = (listing.entries.iter())
        .filter(|file| listing.paths(file).any(is_photo))
        .collect();
    assert_eq!(photos.len(), 340);
    for photo in photos {
        assert!(photo.created < NOW - 3000 * DAY);
        assert!(photo.names[0].created > NOW - 3 * DAY);
    }
}

#[test]
fn the_later_disk_is_the_first_one_with_changes() {
    let first = list(NOW);
    let later = list_of(disk_later(NOW + 300_000_000)); // Half a minute later.
    let result = compare(&Before::new(&first), &later);
    let paths = |changes: &whatfilled_arrivals::Changes| -> Vec<(String, u64)> {
        let files = changes.files.iter().map(|change| {
            let path = later.paths(&later.entries[change.at]).next().unwrap();
            (path, change.bytes)
        });
        files.collect()
    };

    let new = paths(&result.new);
    assert_eq!(new.len(), 8, "{new:?}");
    assert_eq!(
        new[0],
        (
            r"Games\Tidewick Hollow\data\patch-01.pak".into(),
            3 * GB + 120 * MB
        )
    );
    assert!(
        new.iter()
            .filter(|(path, _)| path.contains("From my phone"))
            .count()
            == 6
    );
    // The Master File Table grew with the new records. Nothing else did, but the virtual disk.
    let grew = paths(&result.grew);
    assert_eq!(grew[0], ("VMs\\workshop.vhdx".into(), 6 * GB + 410 * MB));
    assert!(grew[1..].iter().all(|(path, _)| path == "$MFT"), "{grew:?}");
    assert_eq!(
        paths(&result.shrank),
        [(
            r"Users\alex\AppData\Local\Mail\archive.mbox".into(),
            754 * MB
        )]
    );

    // By folder: the app's oldest version, with its folder, and ten downloads.
    let gone: Vec<(String, u64)> = result
        .gone
        .folders
        .iter()
        .map(|gone| {
            let folder = &later.entries[gone.at.unwrap()];
            (later.paths(folder).next().unwrap(), gone.sum.files)
        })
        .collect();
    let mut gone_from: Vec<&str> = gone.iter().map(|(path, _)| path.as_str()).collect();
    gone_from.sort_unstable();
    assert_eq!(
        gone_from,
        [r"Users\alex\AppData\Local\Inkwren", r"Users\alex\Downloads"]
    );
    assert!(
        gone.contains(&(r"Users\alex\AppData\Local\Inkwren".into(), 16)),
        "{gone:?}"
    );
    assert!(
        gone.contains(&(r"Users\alex\Downloads".into(), 10)),
        "{gone:?}"
    );
    // By name: all but one, which is under 1 MB. Some were in the folder that is gone too.
    let named: Vec<String> = result
        .gone
        .files
        .iter()
        .map(|file| result.gone.path(file))
        .collect();
    assert_eq!((named.len(), result.gone.total.files), (25, 26));
    let version = r"Users\alex\AppData\Local\Inkwren\app-2.0.0\";
    assert!(named.contains(&format!("{version}resources.pak")));
    assert!(named.contains(&format!("{version}library-13.dll")));
    assert_eq!(result.unknown, 0);

    // Read again at once: nothing changed.
    let again = list_of(disk_later(NOW + 600_000_000));
    let result = compare(&Before::new(&later), &again);
    let changes = [&result.new, &result.grew, &result.shrank];
    assert!(changes.iter().all(|changes| changes.files.is_empty()));
    assert!(result.gone.folders.is_empty());
}

#[test]
fn some_files_are_marked_as_downloaded() {
    for listing in [list(NOW), list_of(disk_later(NOW))] {
        let found = downloaded(&listing);
        let path = |at: &usize| listing.paths(&listing.entries[*at]).next().unwrap();
        let is_in = |at: &usize| path(at).starts_with(r"Users\alex\Downloads\");
        assert!(found.files.iter().all(is_in));
        assert!(found.total.bytes > 20 * GB, "{:?}", found.total);
        // Not all of that folder, so that the map shows a share.
        let files = (0..listing.entries.len()).filter(|&at| !listing.entries[at].is_directory);
        let in_folder = files.filter(is_in).count() as u64;
        assert!(found.total.files < in_folder - 20, "{in_folder}");
    }
}
