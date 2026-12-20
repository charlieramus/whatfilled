//! The parser and the two answers, for the disk of the demo.

use whatfilled_arrivals::{Period, Where, arrived, label_of, may_have_grown};
use whatfilled_made_up::{DISK_SIZE, disk};
use whatfilled_ntfs::{Listing, Volume};

const GB: u64 = 1 << 30;
const DAY: u64 = 24 * 36_000_000_000;
/// 2026-12-19, noon.
const NOW: u64 = 134_101_008_000_000_000;

fn list(now: u64) -> Listing {
    let image = disk(now);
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
        assert!(entry.created <= NOW && entry.modified <= NOW);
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
