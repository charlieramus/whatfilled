//! A run list: where the clusters of a file are.
#![no_main]

use libfuzzer_sys::fuzz_target;
use whatfilled_ntfs::parse_runs;

fuzz_target!(|data: &[u8]| {
    if let Ok(runs) = parse_runs(data) {
        // The shortest run is 2 bytes, and the end mark is 1.
        assert!(runs.len() <= data.len() / 2);
        assert!(runs.iter().all(|run| run.clusters > 0));
    }
});
