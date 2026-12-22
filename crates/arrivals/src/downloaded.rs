use whatfilled_ntfs::{Entry, Listing};

use crate::{Sum, files, largest_first};

/// The stream that Windows and browsers add to a file from the internet.
const MARK: &str = "Zone.Identifier";

/// Files with the mark of a download. Others can be from the internet too: many programs set no mark,
/// and it can be removed. It can also be from a local network.
#[derive(Debug, Clone, Default)]
pub struct Downloaded {
    pub total: Sum,
    /// Positions in [`Listing::entries`], largest first.
    pub files: Vec<usize>,
}

/// Whether this file has the mark of a download. Only that: what is in the mark can have the address
/// that the file is from, which is private, so nothing here ever has it.
pub fn is_marked(file: &Entry) -> bool {
    // NTFS keeps the letters as they were written, and Windows finds a stream by either case.
    let mut streams = file.alternate_streams.iter();
    streams.any(|stream| stream.name.eq_ignore_ascii_case(MARK))
}

/// Finds all files with the mark, whenever they arrived.
pub fn downloaded(listing: &Listing) -> Downloaded {
    let mut result = Downloaded::default();
    for (at, file) in files(listing).filter(|(_, file)| is_marked(file)) {
        result.total.add(file.on_disk);
        result.files.push(at);
    }
    largest_first(listing, &mut result.files);
    result
}
