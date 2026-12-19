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

/// A file or folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub reference: FileReference,
    pub is_directory: bool,
    /// The created date that Windows shows. Programs can change it.
    pub created: u64,
    pub modified: u64,
    /// One for each hard link.
    pub names: Vec<Name>,
    /// Logical size of the contents, without alternate data streams.
    pub size: u64,
    /// Allocated bytes, including alternate data streams. 0 for a folder: the space that
    /// its index takes is not counted.
    pub on_disk: u64,
    pub alternate_streams: Vec<AlternateStream>,
}

/// One name of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub text: String,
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
            let mut parts = vec![name.text.as_str()];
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
        let mut files = Vec::new();
        let mut unreadable = Vec::new();
        self.each_record(CHUNK_SIZE, |number, record| {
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
                Ok(mut file) => {
                    // Not needed for the list, and it can take more memory than all the rest.
                    for stream in &mut file.streams {
                        stream.runs = Vec::new();
                    }
                    files.push(file);
                }
                Err(e) => unreadable.push((number, e)),
            }
        });
        Listing {
            entries: connect(files),
            unreadable,
        }
    }
}

/// Turns files into entries, and finds the folder that each name is in.
///
/// Afterwards, going from any entry to its parent again and again always ends.
fn connect(files: Vec<File>) -> Vec<Entry> {
    // Record number, sequence and whether it is a folder. Sorted, because the records were
    // read in order.
    let known: Vec<(FileReference, bool)> = files
        .iter()
        .map(|file| (file.reference, file.is_directory))
        .collect();
    let find_folder = |parent: FileReference| {
        let at = known
            .binary_search_by_key(&parent.record, |(reference, _)| reference.record)
            .ok()?;
        // With another sequence, the folder is gone and something else has its record.
        (known.get(at) == Some(&(parent, true))).then_some(at)
    };
    let mut entries: Vec<Entry> = files
        .into_iter()
        .map(|file| make_entry(file, find_folder))
        .collect();
    cut_endless_paths(&mut entries);
    entries
}

fn make_entry(file: File, find_folder: impl Fn(FileReference) -> Option<usize>) -> Entry {
    let is_root = file.reference.record == ROOT;
    let mut names: Vec<Name> = file
        .names
        .into_iter()
        .map(|name| Name {
            text: name.name,
            created: name.created,
            // The top folder says that it is in itself.
            parent: if is_root {
                None
            } else {
                find_folder(name.parent)
            },
        })
        .collect();
    if names.is_empty() {
        names.push(Name {
            text: format!("<record {} has no name>", file.reference.record),
            created: file.info.created,
            parent: None,
        });
    }

    let mut entry = Entry {
        reference: file.reference,
        is_directory: file.is_directory,
        created: file.info.created,
        modified: file.info.modified,
        names,
        size: 0,
        on_disk: 0,
        alternate_streams: Vec::new(),
    };
    for stream in file.streams {
        entry.on_disk = entry.on_disk.saturating_add(stream.on_disk);
        if stream.name.is_empty() {
            entry.size = stream.size;
        } else {
            entry.alternate_streams.push(AlternateStream {
                name: stream.name,
                size: stream.size,
                on_disk: stream.on_disk,
            });
        }
    }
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
