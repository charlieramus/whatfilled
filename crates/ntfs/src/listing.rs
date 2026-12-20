use crate::volume::File;
use crate::{Error, FileReference, ReadAt, Volume};

/// The folder that [`Listing::paths`] shows for files whose real folder cannot be found.
/// Windows does not allow `<` in names, so it cannot be mistaken for a real folder.
pub const UNKNOWN_LOCATION: &str = "<unknown location>";

/// The record of the volume's top folder.
const ROOT: u64 = 5;
/// The first records are NTFS's own. Some are reserved, and are in use without a name.
const FIRST_NORMAL_RECORD: u64 = 24;
/// The longest path that Windows can use, in UTF-16 units. Without a limit, a small image with
/// folders inside each other could give every file a path of many megabytes.
const MAX_PATH: usize = 32_767;
/// A folder that cannot exist, because record numbers on disk have 48 bits.
const NOWHERE: FileReference = FileReference {
    record: u64::MAX,
    sequence: 0,
};
/// How much of the Master File Table to read at a time.
const CHUNK_SIZE: u64 = 1024 * 1024;

/// Everything on a volume.
#[derive(Debug)]
pub struct Listing {
    /// Every file and folder once, in order of record number. This includes the top folder
    /// and NTFS's own files, such as `$MFT`.
    pub entries: Vec<Entry>,
    /// Records that could not be read, and why. Their files are missing from `entries`.
    pub unreadable: Vec<(u64, Error)>,
}

/// A file or folder. Drives can have millions, so this is kept small: a `Box` has no unused
/// room, as a `Vec` or a `String` can have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub reference: FileReference,
    pub is_directory: bool,
    /// The created date that Windows shows. Programs can change it.
    pub created: u64,
    pub modified: u64,
    /// One for each hard link.
    pub names: Box<[Name]>,
    /// Logical size of the contents, without alternate data streams.
    pub size: u64,
    /// Allocated bytes, including alternate data streams. 0 for a folder: the space that
    /// its index takes is not counted.
    pub on_disk: u64,
    pub alternate_streams: Box<[AlternateStream]>,
}

/// One name of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub text: Box<str>,
    /// The created date stored with this name. See [`FileName::created`](crate::FileName).
    pub created: u64,
    /// Position in [`Listing::entries`] of the folder it is in. `None` if that is unknown, or
    /// if this is the top folder.
    pub parent: Option<usize>,
}

/// Extra contents that a file has beside its normal ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlternateStream {
    pub name: String,
    pub size: u64,
    pub on_disk: u64,
}

impl Listing {
    /// Allocated bytes of all files. A file with several names counts once.
    pub fn total_on_disk(&self) -> u64 {
        self.entries
            .iter()
            .fold(0, |sum, entry| sum.saturating_add(entry.on_disk))
    }

    /// The full path for each name of an entry, without a drive letter. The top folder's is
    /// empty. Files whose folder is gone are under [`UNKNOWN_LOCATION`].
    pub fn paths<'a>(&'a self, entry: &'a Entry) -> impl Iterator<Item = String> + 'a {
        entry.names.iter().map(|name| {
            if entry.reference.record == ROOT {
                return String::new();
            }
            let mut parts = vec![&*name.text];
            let mut parent = name.parent;
            // `cut_endless_paths` made sure that this ends.
            loop {
                let Some(folder) = parent.and_then(|at| self.entries.get(at)) else {
                    parts.push(UNKNOWN_LOCATION);
                    break;
                };
                if folder.reference.record == ROOT {
                    break;
                }
                let Some(name) = folder.names.first() else {
                    break;
                };
                parts.push(&name.text);
                parent = name.parent;
            }
            parts.reverse();
            parts.join("\\")
        })
    }
}

impl<R: ReadAt> Volume<R> {
    /// Reads every record and returns all files and folders.
    ///
    /// A record that cannot be read does not stop it: see [`Listing::unreadable`].
    pub fn list(&self) -> Listing {
        self.gather(|_, _| true).0
    }

    /// The same, for showing how far it is and for stopping early. About every 1000 records, it
    /// calls `go_on` with how many are done and how many there are. `None` if that said `false`.
    pub fn list_while(&self, go_on: impl FnMut(u64, u64) -> bool) -> Option<Listing> {
        let (listing, is_whole) = self.gather(go_on);
        is_whole.then_some(listing)
    }

    fn gather(&self, mut go_on: impl FnMut(u64, u64) -> bool) -> (Listing, bool) {
        // Drives can have millions of files, so each one is turned into its final, small form
        // at once. If there is no room for all of them, the list grows as it goes.
        let mut entries = Vec::new();
        let count = usize::try_from(self.record_count).unwrap_or(0);
        let _ = entries.try_reserve_exact(count);
        // The folder that each name is in, for the names of all entries in order.
        let mut folders = Vec::new();
        let mut unreadable = Vec::new();
        let total = self.record_count;
        let ask = |done| go_on(done, total);
        let is_whole = self.each_record(CHUNK_SIZE, ask, |number, record| {
            let file = match record {
                // Never used. Its bytes are still zero.
                Err(Error::BadSignature([0, 0, 0, 0])) => return,
                // Deleted, or read together with the record that it continues.
                Ok(record) if !record.in_use || record.base.is_some() => return,
                Ok(record) => self.file_from(number, &record),
                Err(e) => Err(e),
            };
            match file {
                Ok(file) if file.names.is_empty() && number < FIRST_NORMAL_RECORD => {}
                Ok(file) => {
                    entries.push(make_entry(file, &mut folders));
                }
                Err(e) => unreadable.push((number, e)),
            }
        });
        connect(&mut entries, &folders);
        let listing = Listing {
            entries,
            unreadable,
        };
        (listing, is_whole)
    }
}

/// Finds the entry of the folder that each name is in. `folders` has one for every name, in the
/// order of the entries.
///
/// Afterwards, going from any entry to its parent again and again always ends.
fn connect(entries: &mut [Entry], folders: &[FileReference]) {
    // Sorted by record number, because the records were read in order.
    let known: Vec<(FileReference, usize)> = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.is_directory)
        .map(|(at, entry)| (entry.reference, at))
        .collect();
    let find_folder = |parent: FileReference| {
        let at = known
            .binary_search_by_key(&parent.record, |(reference, _)| reference.record)
            .ok()?;
        // With another sequence, the folder is gone and something else has its record.
        known
            .get(at)
            .filter(|(reference, _)| *reference == parent)
            .map(|&(_, at)| at)
    };
    let mut folders = folders.iter();
    for name in entries.iter_mut().flat_map(|entry| &mut entry.names) {
        name.parent = folders.next().and_then(|&folder| find_folder(folder));
    }
    cut_endless_paths(entries);
}

/// Turns a file into an entry, and adds the folder of each of its names to `folders`.
fn make_entry(file: File, folders: &mut Vec<FileReference>) -> Entry {
    // Most files have one name, so room for more would waste a lot of memory.
    let mut names = Vec::with_capacity(file.names.len().max(1));
    for name in file.names {
        // The top folder says that it is in itself.
        let is_root = file.reference.record == ROOT;
        folders.push(if is_root { NOWHERE } else { name.parent });
        names.push(Name {
            text: name.name.into(),
            created: name.created,
            parent: None, // See `connect`.
        });
    }
    if names.is_empty() {
        folders.push(NOWHERE);
        names.push(Name {
            text: format!("<record {} has no name>", file.reference.record).into(),
            created: file.info.created,
            parent: None,
        });
    }

    let mut alternate_streams = Vec::new();
    let mut entry = Entry {
        reference: file.reference,
        is_directory: file.is_directory,
        created: file.info.created,
        modified: file.info.modified,
        names: names.into(),
        size: 0,
        on_disk: 0,
        alternate_streams: Box::default(),
    };
    for stream in file.streams {
        entry.on_disk = entry.on_disk.saturating_add(stream.on_disk);
        if stream.name.is_empty() {
            entry.size = stream.size;
        } else {
            alternate_streams.push(AlternateStream {
                name: stream.name,
                size: stream.size,
                on_disk: stream.on_disk,
            });
        }
    }
    entry.alternate_streams = alternate_streams.into();
    entry
}

/// On a damaged volume, folders can contain each other. Any folder that cannot be reached from
/// a top one, or has a longer path than Windows allows, loses its parent. It then shows up in the
/// unknown location, with its files still in it.
fn cut_endless_paths(entries: &mut [Entry]) {
    // Length of a folder's first name, which is the one that paths use.
    let name_length = |at: usize| {
        let name = entries.get(at).and_then(|entry| entry.names.first());
        name.map_or(0, |name| name.text.encode_utf16().count())
    };
    let mut level = Vec::new(); // (folder, length of its path)
    let mut inside = Vec::new(); // (folder, a folder directly in it)
    for (at, entry) in entries.iter().enumerate() {
        if entry.is_directory {
            match entry.names.first().and_then(|name| name.parent) {
                Some(parent) => inside.push((parent, at)),
                None if entry.reference.record == ROOT => level.push((at, 0)),
                None => level.push((at, UNKNOWN_LOCATION.len() + 1 + name_length(at))),
            }
        }
    }
    inside.sort_unstable();

    // Go down one level at a time. Every folder is in one other, so none is seen twice.
    let mut reached = vec![false; entries.len()];
    while !level.is_empty() {
        let mut next = Vec::new();
        for (folder, length) in level {
            if let Some(reached) = reached.get_mut(folder) {
                *reached = true;
            }
            let first = inside.partition_point(|&(parent, _)| parent < folder);
            let children = inside.iter().skip(first);
            next.extend(
                children
                    .take_while(|&&(parent, _)| parent == folder)
                    .map(|&(_, child)| {
                        // The top folder's own path is empty, so nothing comes after it.
                        let before = if length == 0 { 0 } else { length + 1 };
                        (child, before + name_length(child))
                    })
                    .filter(|&(_, length)| length <= MAX_PATH),
            );
        }
        level = next;
    }
    for (entry, reached) in entries.iter_mut().zip(reached) {
        if entry.is_directory && !reached {
            entry.names.iter_mut().for_each(|name| name.parent = None);
        }
    }
}
