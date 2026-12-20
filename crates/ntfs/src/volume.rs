use std::collections::HashSet;
use std::io::ErrorKind;

use crate::attribute::{Attribute, Content, Extent};
use crate::values::attribute_list;
use crate::{BootSector, Error, FileName, FileRecord, FileReference, ReadAt, Run, StandardInfo};

/// NTFS never makes an attribute list longer than this.
const MAX_ATTRIBUTE_LIST: u64 = 256 * 1024;

/// An NTFS volume.
pub struct Volume<R> {
    reader: R,
    boot: BootSector,
    /// Where the Master File Table is. It is a file too, and can be in several pieces.
    mft: Vec<Run>,
    /// Where each of those pieces starts in the table, in bytes.
    mft_starts: Vec<u64>,
    pub(crate) record_count: u64,
}

/// Everything the records say about one file or folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    pub reference: FileReference,
    pub is_directory: bool,
    pub info: StandardInfo,
    /// One for each hard link. A short name is left out, unless there is nothing else.
    pub names: Vec<FileName>,
    /// The data, in the order found. The file's own contents are the stream with no name.
    /// Folders usually have none.
    pub streams: Vec<Stream>,
}

/// The contents of a file, or one of its alternate data streams.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stream {
    pub name: String,
    /// Logical size in bytes.
    pub size: u64,
    /// Bytes in allocated clusters. 0 if the contents are stored in the record.
    pub on_disk: u64,
    /// Where the contents are. Empty if they are stored in the record.
    pub runs: Vec<Run>,
}

impl<R: ReadAt> Volume<R> {
    /// Reads the boot sector, and finds the whole Master File Table.
    ///
    /// # Errors
    /// If the volume cannot be read, is not NTFS, or its first record is damaged. That record
    /// describes the table itself, so nothing can be found without it. Also if the table does
    /// not fit on the volume, as in an image that was cut short.
    pub fn open(reader: R) -> Result<Volume<R>, Error> {
        let mut sector = [0; 512];
        reader.read_at(0, &mut sector)?;
        let boot = BootSector::parse(&sector)?;

        let mut raw = vec![0; boot.record_size_in_memory()];
        reader.read_at(boot.mft_offset()?, &mut raw)?;
        let first = FileRecord::parse(&raw)?;
        let mut volume = Volume {
            reader,
            boot,
            mft: Vec::new(),
            mft_starts: Vec::new(),
            record_count: 0,
        };
        volume.set_table(first_runs_of_data(&first)?);
        // If the table is in very many pieces, the rest of its run list is in other records.
        // NTFS keeps those in the first piece, which can be read by now.
        let table = volume
            .file_from(0, &first)?
            .streams
            .into_iter()
            .find(|stream| stream.name.is_empty())
            .ok_or(Error::BadRecord("the MFT has no contents"))?;
        volume.check_table(&table.runs)?;
        volume.record_count = table.size / u64::from(volume.boot.record_size);
        volume.set_table(table.runs);
        Ok(volume)
    }

    fn set_table(&mut self, runs: Vec<Run>) {
        let cluster_size = u64::from(self.boot.cluster_size);
        self.mft_starts = runs
            .iter()
            .scan(0u64, |next, run| {
                let start = *next;
                *next = next.saturating_add(run.clusters.saturating_mul(cluster_size));
                Some(start)
            })
            .collect();
        self.mft = runs;
    }

    /// Makes sure that the table really takes as much of the volume as it says. Every number
    /// about its size comes from the disk, so without this a small image could claim billions
    /// of records.
    fn check_table(&self, runs: &[Run]) -> Result<(), Error> {
        let mut pieces = runs
            .iter()
            .map(|run| Some((run.start?, run.clusters)))
            .collect::<Option<Vec<_>>>()
            .ok_or(Error::BadRecord("the MFT has a gap"))?;
        pieces.sort_unstable();
        let mut end = 0;
        for (start, clusters) in pieces {
            if start < end {
                return Err(Error::BadRecord("the MFT uses a cluster twice"));
            }
            end = start.saturating_add(clusters);
        }

        // Nothing overlaps, so if the last piece is there, the volume has room for all of them.
        let mut sector = [0; 512];
        let last = end
            .checked_mul(u64::from(self.boot.cluster_size))
            .and_then(|end| end.checked_sub(512))
            .ok_or(Error::BadRecord("the MFT's position"))?;
        match self.reader.read_at(last, &mut sector) {
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => {
                Err(Error::BadRecord("the MFT goes past the end of the volume"))
            }
            // A bad spot on the disk costs the records in it, not the whole list.
            _ => Ok(()),
        }
    }

    pub fn boot(&self) -> &BootSector {
        &self.boot
    }

    /// Reads one record of the Master File Table.
    ///
    /// # Errors
    /// If it cannot be read or is not a valid record.
    pub fn record(&self, number: u64) -> Result<FileRecord, Error> {
        let offset = number
            .checked_mul(u64::from(self.boot.record_size))
            .ok_or(Error::BadRecord("record number"))?;
        let mut raw = vec![0; self.boot.record_size_in_memory()];
        self.read_table(offset, &mut raw)?;
        FileRecord::parse(&raw)
    }

    /// Calls `each` for every record in the table, in order. It reads about `chunk_size` bytes
    /// at a time, because reading records one by one is slow on a real drive.
    ///
    /// Before each of those reads, it asks `go_on` with the number of records that are done.
    /// Returns whether it got to the end.
    pub(crate) fn each_record(
        &self,
        chunk_size: u64,
        mut go_on: impl FnMut(u64) -> bool,
        mut each: impl FnMut(u64, Result<FileRecord, Error>),
    ) -> bool {
        let record_size = self.boot.record_size_in_memory();
        let per_chunk = (chunk_size / u64::from(self.boot.record_size)).max(1);
        let mut buffer = Vec::new();
        let mut number = 0;
        while number < self.record_count {
            if !go_on(number) {
                return false;
            }
            let count = per_chunk.min(self.record_count - number);
            let size = usize::try_from(count)
                .unwrap_or(1)
                .saturating_mul(record_size);
            buffer.resize(size, 0);
            let offset = number.saturating_mul(u64::from(self.boot.record_size));
            let whole = self.read_table(offset, &mut buffer).is_ok();
            for (raw, number) in buffer.chunks_exact(record_size).zip(number..) {
                // If one bad spot made the chunk fail, the other records can still be read.
                let record = if whole {
                    FileRecord::parse(raw)
                } else {
                    self.record(number)
                };
                each(number, record);
            }
            number += count;
        }
        true
    }

    /// Reads everything about one file, including what continues in other records.
    ///
    /// # Errors
    /// If the record is not in use, only continues another one, or makes no sense.
    pub fn file(&self, number: u64) -> Result<File, Error> {
        let record = self.record(number)?;
        self.file_from(number, &record)
    }

    pub(crate) fn file_from(&self, number: u64, record: &FileRecord) -> Result<File, Error> {
        if !record.in_use {
            return Err(Error::BadRecord("not in use"));
        }
        if record.base.is_some() {
            return Err(Error::BadRecord("continues another record"));
        }
        let reference = FileReference {
            record: number,
            sequence: record.sequence,
        };
        let mut parts = Parts::default();
        let own = record.attributes().collect::<Result<Vec<_>, _>>()?;
        match own.iter().find(|a| a.kind == Attribute::ATTRIBUTE_LIST) {
            None => own.into_iter().try_for_each(|a| parts.add(a))?,
            Some(list) => {
                let list = self.contents(list)?;
                self.add_listed(reference, record, &list, &mut parts)?;
            }
        }
        parts.finish(reference, record.is_directory, &self.boot)
    }

    /// Adds every attribute that the list names, from whichever record holds it.
    ///
    /// This cannot loop. Other records must name this file as their base and may not have a
    /// list of their own, so nothing is ever followed more than one step.
    ///
    /// It ends at the first line that is wrong. Every record of a malicious volume can share one
    /// very long list, so going through all of it each time would take hours.
    fn add_listed(
        &self,
        file: FileReference,
        record: &FileRecord,
        list: &[u8],
        parts: &mut Parts,
    ) -> Result<(), Error> {
        let mut others = Vec::new();
        let mut opened = HashSet::new();
        // Attributes that are in the records opened so far, and have not been listed yet.
        let mut unlisted = HashSet::new();
        let mut listed = HashSet::new();
        for entry in attribute_list(list) {
            let entry = entry?;
            if entry.kind == Attribute::ATTRIBUTE_LIST {
                return Err(Error::BadRecord("attribute list names itself"));
            }
            let holder = entry.record;
            if opened.insert(holder) {
                let other = (holder != file)
                    .then(|| self.continuation(file, holder))
                    .transpose()?;
                for attribute in other.as_ref().unwrap_or(record).attributes() {
                    let attribute = attribute?;
                    if attribute.kind == Attribute::ATTRIBUTE_LIST && holder != file {
                        return Err(Error::BadRecord("attribute list inside another"));
                    }
                    unlisted.insert((holder, attribute.kind, attribute.id));
                }
                others.extend(other.map(|other| (holder, other)));
            }
            // This also refuses a line that is there twice. Otherwise one attribute could be
            // counted, and kept in memory, thousands of times.
            let key = (holder, entry.kind, entry.id);
            if !unlisted.remove(&key) {
                return Err(Error::BadRecord("listed attribute is missing"));
            }
            listed.insert(key);
        }

        let others = others.iter().map(|(holder, other)| (*holder, other));
        for (holder, record) in std::iter::once((file, record)).chain(others) {
            for attribute in record.attributes() {
                let attribute = attribute?;
                if listed.remove(&(holder, attribute.kind, attribute.id)) {
                    parts.add(attribute)?;
                }
            }
        }
        Ok(())
    }

    /// Reads a record that continues `file`.
    fn continuation(
        &self,
        file: FileReference,
        holder: FileReference,
    ) -> Result<FileRecord, Error> {
        let other = self.record(holder.record)?;
        if !other.in_use || other.base != Some(file) {
            return Err(Error::BadRecord(
                "attribute list names another file's record",
            ));
        }
        if other.sequence != holder.sequence {
            return Err(Error::BadRecord("attribute list is out of date"));
        }
        Ok(other)
    }

    /// The bytes of an attribute list, wherever they are.
    fn contents(&self, attribute: &Attribute<'_>) -> Result<Vec<u8>, Error> {
        let extent = match &attribute.content {
            Content::Resident(value) => return Ok(value.to_vec()),
            Content::NonResident(extent) => extent,
        };
        let size = Some(extent.size)
            .filter(|&size| size <= MAX_ATTRIBUTE_LIST)
            .and_then(|size| usize::try_from(size).ok())
            .ok_or(Error::BadRecord("attribute list size"))?;
        let mut bytes = vec![0; size];
        self.read_runs(&extent.runs, 0, &mut bytes)?;
        Ok(bytes)
    }

    /// Fills `buf` from the Master File Table, starting `offset` bytes into it.
    fn read_table(&self, offset: u64, buf: &mut [u8]) -> Result<(), Error> {
        // Going through all pieces for every record would be slow if there are very many.
        let next = self.mft_starts.partition_point(|&start| start <= offset);
        let piece = next.saturating_sub(1);
        let start = self.mft_starts.get(piece).copied().unwrap_or(0);
        let runs = self.mft.get(piece..).unwrap_or_default();
        self.read_runs(runs, offset - start, buf)
    }

    /// Fills `buf` from the contents that `runs` describe, starting `offset` bytes into them.
    fn read_runs(&self, runs: &[Run], offset: u64, buf: &mut [u8]) -> Result<(), Error> {
        let cluster_size = u64::from(self.boot.cluster_size);
        let mut skip = offset;
        let mut rest = buf;
        for run in runs {
            if rest.is_empty() {
                break;
            }
            let length = run.clusters.saturating_mul(cluster_size);
            if skip >= length {
                skip -= length;
                continue;
            }
            let from = run
                .start
                .and_then(|start| start.checked_mul(cluster_size)?.checked_add(skip))
                .ok_or(Error::BadRecord("contents in a gap"))?;
            let size = usize::try_from(length - skip)
                .unwrap_or(usize::MAX)
                .min(rest.len());
            let (part, after) = rest
                .split_at_mut_checked(size)
                .ok_or(Error::BadRecord("contents end too early"))?;
            self.reader.read_at(from, part)?;
            rest = after;
            skip = 0;
        }
        if rest.is_empty() {
            Ok(())
        } else {
            Err(Error::BadRecord("contents end too early"))
        }
    }
}

/// The part of a record's contents that the record itself describes.
fn first_runs_of_data(record: &FileRecord) -> Result<Vec<Run>, Error> {
    for attribute in record.attributes() {
        let attribute = attribute?;
        if let (Attribute::DATA, "", Content::NonResident(extent)) =
            (attribute.kind, attribute.name.as_str(), attribute.content)
        {
            return Ok(extent.runs);
        }
    }
    Err(Error::BadRecord("the MFT has no run list"))
}

/// The attributes of one file, gathered from one or more records.
#[derive(Default)]
struct Parts {
    info: Option<StandardInfo>,
    names: Vec<FileName>,
    /// Contents that are stored in a record: the stream's name and size.
    small: Vec<(String, u64)>,
    /// Parts of contents that are stored elsewhere, with the stream's name.
    extents: Vec<(String, Extent)>,
}

impl Parts {
    fn add(&mut self, attribute: Attribute<'_>) -> Result<(), Error> {
        match (attribute.kind, attribute.content) {
            (Attribute::STANDARD_INFORMATION, Content::Resident(value)) => {
                self.info = Some(StandardInfo::parse(value)?);
            }
            (Attribute::FILE_NAME, Content::Resident(value)) => {
                self.names.push(FileName::parse(value)?);
            }
            (Attribute::DATA, Content::Resident(value)) => {
                let size = u64::try_from(value.len()).unwrap_or(u64::MAX);
                self.small.push((attribute.name, size));
            }
            (Attribute::DATA, Content::NonResident(extent)) => {
                self.extents.push((attribute.name, extent));
            }
            (Attribute::STANDARD_INFORMATION | Attribute::FILE_NAME, Content::NonResident(_)) => {
                return Err(Error::BadRecord("dates or name stored outside the record"));
            }
            _ => {} // Folder indexes, permissions and other things we do not use.
        }
        Ok(())
    }

    fn finish(
        mut self,
        reference: FileReference,
        is_directory: bool,
        boot: &BootSector,
    ) -> Result<File, Error> {
        let info = self.info.ok_or(Error::BadRecord("no dates"))?;
        if self.names.iter().any(|name| !name.is_short) {
            self.names.retain(|name| !name.is_short);
        }

        let mut streams: Vec<Stream> = Vec::new();
        for (name, size) in self.small {
            streams.push(Stream {
                name,
                size,
                on_disk: 0,
                runs: Vec::new(),
            });
        }
        // The parts of one stream end up next to each other, in order.
        self.extents
            .sort_by(|(a, x), (b, y)| (a, x.first_cluster).cmp(&(b, y.first_cluster)));
        for parts in self.extents.chunk_by(|(a, _), (b, _)| a == b) {
            streams.push(join_extents(parts, boot)?);
        }
        Ok(File {
            reference,
            is_directory,
            info,
            names: self.names,
            streams,
        })
    }
}

/// Joins the parts of one stream, and checks that they fit together and on the volume.
fn join_extents(parts: &[(String, Extent)], boot: &BootSector) -> Result<Stream, Error> {
    let (name, first) = parts.first().ok_or(Error::BadRecord("empty stream"))?;
    let cluster_size = u64::from(boot.cluster_size);
    let volume_clusters = boot.total_sectors / u64::from(boot.cluster_size / boot.sector_size);

    let mut length = 0u64;
    let mut allocated = 0u64;
    let mut runs = Vec::new();
    for (_, part) in parts {
        if part.first_cluster != length {
            return Err(Error::BadRecord("part of the run list is missing"));
        }
        for run in &part.runs {
            length = length
                .checked_add(run.clusters)
                .ok_or(Error::BadRecord("run length"))?;
            if let Some(start) = run.start {
                if start
                    .checked_add(run.clusters)
                    .is_none_or(|end| end > volume_clusters)
                {
                    return Err(Error::BadRecord("run outside the volume"));
                }
                allocated = allocated
                    .checked_add(run.clusters)
                    .ok_or(Error::BadRecord("run length"))?;
            }
            runs.push(*run);
        }
    }
    if allocated > volume_clusters {
        return Err(Error::BadRecord("stream is larger than the volume"));
    }
    // Compared in clusters, because a gap can be too long to count in bytes.
    if first.size.div_ceil(cluster_size) > length {
        return Err(Error::BadRecord("stream is larger than its run list"));
    }
    Ok(Stream {
        name: name.clone(),
        size: first.size,
        on_disk: allocated
            .checked_mul(cluster_size)
            .ok_or(Error::BadRecord("run length"))?,
        runs,
    })
}
