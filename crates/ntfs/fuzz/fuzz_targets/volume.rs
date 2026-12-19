//! A whole small volume: boot sector, Master File Table, and the list made from them.
#![no_main]

use libfuzzer_sys::fuzz_target;
use whatfilled_ntfs::Volume;

fuzz_target!(|data: &[u8]| {
    let Ok(volume) = Volume::open(data) else {
        return;
    };
    let listing = volume.list();
    // Every record is at least one 512-byte sector of the image, and is counted once.
    assert!(listing.entries.len() + listing.unreadable.len() <= data.len() / 512);
    for entry in &listing.entries {
        let mut paths = 0;
        for path in listing.paths(entry) {
            // The longest folder path that Windows can use, a mark, and a name.
            assert!(path.encode_utf16().count() <= 32_767 + 1 + 255);
            paths += 1;
        }
        assert_eq!(paths, entry.names.len());
    }
    let _ = listing.total_on_disk();
});
