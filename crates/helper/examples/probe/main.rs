//! Reads a live drive and prints numbers about it. It never prints a name from the drive.
//!
//!     cargo build --release --example probe
//!     target\release\examples\probe.exe C:
//!
//! The second command needs an admin terminal. Instead of a drive, it also takes a file with the
//! image of a volume, which needs no admin. After a drive, `compare` adds a comparison with what
//! Windows says about every file, and where the total comes from. That can take over ten minutes on a
//! full drive. Folders after `compare`, such as `Windows\System32`, limit it to what is in them, and
//! `record:123` to the folder that this record is in.
//!
//! `dates` instead of `compare` shows how the two created dates of each file differ. A folder after
//! it is the only case where names are printed. It is meant for `scripts/date-cases.ps1`.

mod compare;
mod dates;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs::File;
use std::io::{self, Seek, SeekFrom};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use whatfilled_helper::{SectorReader, Source};
use whatfilled_ntfs::{BootSector, ReadAt, Volume};

static NOW: AtomicUsize = AtomicUsize::new(0);
static MOST: AtomicUsize = AtomicUsize::new(0);

/// The normal allocator, but it keeps count. The same as in the parser's memory test.
struct Counting;

// SAFETY: every call is passed on unchanged to the system's allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = NOW.fetch_add(layout.size(), Relaxed) + layout.size();
        MOST.fetch_max(now, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        NOW.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// Adds up the time that reading takes.
struct Timed<'a, R>(R, &'a Cell<Duration>);

impl<R: ReadAt> ReadAt for Timed<'_, R> {
    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        let started = Instant::now();
        let result = self.0.read_at(offset, buf);
        self.1.set(self.1.get() + started.elapsed());
        result
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let target = std::env::args().nth(1).ok_or("usage: probe <drive>")?;
    let extra = std::env::args().nth(2).unwrap_or_default();
    let path = match target.trim_end_matches(':') {
        letter if letter.len() == 1 => format!(r"\\.\{letter}:"),
        _ => target.clone(),
    };
    let mut file = File::open(&path)?;

    let started = Instant::now();
    let reading = Cell::new(Duration::ZERO);
    let reader = Timed(SectorReader::new(file.try_clone()?)?, &reading);
    let volume = Volume::open(reader)?;
    let opened = started.elapsed();
    let table = volume.file(0)?;
    let table = table
        .streams
        .iter()
        .find(|stream| stream.name.is_empty())
        .ok_or("the MFT has no contents")?;
    let boot = volume.boot().clone();
    println!("sector size            {}", boot.sector_size);
    println!("cluster size           {}", boot.cluster_size);
    println!("record size            {}", boot.record_size);
    println!("MFT: bytes             {}", table.size);
    println!("MFT: pieces            {}", table.runs.len());
    println!(
        "MFT: records           {}",
        table.size / u64::from(boot.record_size)
    );

    // Seconds from 1601, where Windows starts counting, to 1970.
    let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH)?;
    let windows_now = (since_1970 + Duration::from_secs(11_644_473_600)).as_nanos() / 100;
    let before = NOW.load(Relaxed);
    MOST.store(before, Relaxed);
    reading.set(Duration::ZERO);
    let started = Instant::now();
    let listing = volume.list();
    let listed = started.elapsed();
    let most = MOST.load(Relaxed) - before;
    let kept = NOW.load(Relaxed) - before;

    let folders = listing.entries.iter().filter(|e| e.is_directory).count();
    let names: usize = listing.entries.iter().map(|e| e.names.len()).sum();
    let several = listing.entries.iter().filter(|e| e.names.len() > 1).count();
    let is_root = |record: u64| record == 5;
    let lost = listing
        .entries
        .iter()
        .filter(|e| !is_root(e.reference.record) && e.names.iter().any(|n| n.parent.is_none()))
        .count();
    println!("files                  {}", listing.entries.len() - folders);
    println!("folders                {folders}");
    println!("names                  {names}");
    println!("with several names     {several}");
    println!("in an unknown location {lost}");
    println!("total on disk          {}", listing.total_on_disk());
    println!(
        "time to open           {:.1} ms",
        opened.as_secs_f64() * 1e3
    );
    println!("time to list           {:.2} s", listed.as_secs_f64());
    println!(
        "  of which reading     {:.2} s",
        reading.get().as_secs_f64()
    );
    println!("most memory            {:.1} MB", most as f64 / 1e6);
    println!("memory of the list     {:.1} MB", kept as f64 / 1e6);
    println!(
        "most memory per file   {} bytes",
        most / listing.entries.len().max(1)
    );

    println!("unreadable records     {}", listing.unreadable.len());
    let mut reasons = BTreeMap::new();
    for (_, error) in &listing.unreadable {
        *reasons.entry(reason(error)).or_insert(0) += 1;
    }
    for (reason, count) in reasons {
        println!("  {count:>8}  {reason}");
    }

    if extra == "dates" {
        dates::dates(
            &listing,
            windows_now as u64,
            std::env::args().nth(3).as_deref(),
        );
    } else if extra == "compare" {
        let only: Vec<String> = std::env::args().skip(3).collect();
        if only.is_empty() {
            compare::totals(&volume, &listing);
        }
        let started = Instant::now();
        let drive = target.trim_end_matches(':');
        let later = compare::compare(&volume, &listing, drive, windows_now as u64, &only);
        println!(
            "  time to compare             {:.0} s",
            started.elapsed().as_secs_f64()
        );
        if only.is_empty() {
            println!("at the end");
            compare::totals(&volume, &later);
        }
    } else {
        past_the_end(&mut file, &boot);
    }
    Ok(())
}

/// Why a record could not be read, without any bytes from the drive.
fn reason(error: &whatfilled_ntfs::Error) -> String {
    match error {
        whatfilled_ntfs::Error::Io(e) => format!("Windows error {:?}", e.raw_os_error()),
        // NTFS writes BAAD itself, over a record that it found to be damaged.
        whatfilled_ntfs::Error::BadSignature([b'B', b'A', b'A', b'D']) => "marked BAAD".into(),
        whatfilled_ntfs::Error::BadSignature(_) => "does not start with FILE".into(),
        other => other.to_string(),
    }
}

/// Shows what Windows answers around the end of the volume, and what the reader makes of it.
fn past_the_end(file: &mut File, boot: &BootSector) {
    let sector = u64::from(boot.sector_size);
    // Windows does not say where a live volume ends, so look for the first sector it refuses.
    let mut end = 0;
    let mut refused = boot.total_sectors + 2048;
    while end < refused {
        let middle = end + (refused - end) / 2;
        match read(file, middle * sector, sector) {
            Ok(got) if got > 0 => end = middle + 1,
            _ => refused = middle,
        }
    }
    let whole_clusters = boot.total_sectors / u64::from(boot.cluster_size / boot.sector_size)
        * u64::from(boot.cluster_size / boot.sector_size);
    println!("sectors: counted by the boot sector {}", boot.total_sectors);
    println!("sectors: in whole clusters          {whole_clusters}");
    println!("sectors: that Windows lets us read  {end}");

    let end = end * sector;
    let reads = [
        ("unaligned length", 0, 100),
        ("unaligned start", 1, sector),
        ("the last sector", end - sector, sector),
        ("the sector after it", end, sector),
        ("1 before, 1 after", end - sector, 2 * sector),
        ("8 before, 8 after", end - 8 * sector, 16 * sector),
        ("1 MB, half of it after", end - (1 << 19), 1 << 20),
        ("1 MB after the end", end + (1 << 20), sector),
        ("twice the size", end * 2, sector),
        ("4 EB", 1 << 62, sector),
    ];
    let reader = file
        .try_clone()
        .ok()
        .and_then(|f| SectorReader::new(f).ok());
    println!("around that end: what Windows answers | what the reader answers");
    for (case, start, size) in reads {
        let windows = match read(file, start, size) {
            Ok(got) => format!("{got} of {size} bytes"),
            Err(e) => format!("error {:?}, {:?}", e.raw_os_error(), e.kind()),
        };
        let mut buffer = vec![0; size as usize];
        let ours = match reader.as_ref().map(|r| r.read_at(start, &mut buffer)) {
            None => "no reader".into(),
            Some(Ok(())) => "ok".into(),
            Some(Err(e)) => format!("{:?}", e.kind()),
        };
        println!("  {case:<22} {windows} | {ours}");
    }
    match file.seek(SeekFrom::End(0)) {
        Ok(size) => println!("  size from seeking      {size}, found {end}"),
        Err(e) => println!("  size from seeking      error {:?}", e.raw_os_error()),
    }
}

/// One read by Windows, into memory that starts at a multiple of 4096.
fn read(file: &File, start: u64, size: u64) -> io::Result<usize> {
    let mut buffer = vec![0; size as usize + 4096];
    let skip = buffer.as_ptr().align_offset(4096);
    file.read_some(start, &mut buffer[skip..skip + size as usize])
}
