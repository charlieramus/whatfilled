use crate::build::*;

/// How large the made-up disk says it is.
pub const DISK_SIZE: u64 = 500 * GB;

const KB: u64 = 1024;
const MB: u64 = 1024 * KB;
const GB: u64 = 1024 * MB;
const CLUSTER: u64 = 4096;
/// 100 ns units, as in all dates of NTFS.
const DAY: f64 = 24.0 * 36_000_000_000.0;
const ROOT: u64 = 5;
/// Windows was installed this many days ago. Nothing on the disk arrived earlier.
const INSTALLED: f64 = 900.0;

/// The C: drive of Alex, who does not exist. Only the boot sector and the Master File Table are
/// there, because a list of files never needs more.
///
/// All dates count back from `now`, so the same things always happened this week:
/// - a game was installed, 5 days ago,
/// - Windows downloaded an update, 4 days ago,
/// - videos were copied from a phone, 3 days ago,
/// - old photos were unzipped, 2 days ago, and kept their old created dates,
/// - an app updated itself, yesterday, and kept all its old versions, and
/// - a virtual disk changed today. It may have grown.
pub fn disk(now: u64) -> Vec<u8> {
    disk_with(now, false)
}

/// The same disk, read again a little later, for the comparison. In the meantime:
/// - the game downloaded a patch, and more videos were copied from the phone: new,
/// - the virtual disk grew by 6.4 GB,
/// - the mail app made its archive smaller,
/// - the app deleted its oldest version, a folder with everything in it, and
/// - some downloads were deleted.
///
/// Everything else is the same, in the same records: it is the first disk, with changes.
pub fn disk_later(now: u64) -> Vec<u8> {
    disk_with(now, true)
}

fn disk_with(now: u64, later: bool) -> Vec<u8> {
    let mut disk = Disk::new(now);
    disk.later = later;
    disk.ntfs_own();
    let windows = disk.windows();
    disk.programs();
    disk.games();
    disk.alex();
    let vms = disk.folder(ROOT, "VMs", 240.0);
    let grown = if later { 6 * GB + 410 * MB } else { 0 };
    disk.file(vms, "workshop.vhdx", 84 * GB + 311 * MB + grown, 240.0, 0.1);
    disk.file(vms, "workshop.vmcx", 92 * KB, 240.0, 0.1);
    disk.update(windows);
    disk.finish()
}

struct Disk {
    now: u64,
    records: Vec<(u64, Vec<u8>)>,
    next_record: u64,
    next_cluster: u64,
    random: u64,
    /// Whether this is the disk of [`disk_later`].
    later: bool,
    /// While this is true, files and folders take their record, but are gone.
    is_gone: bool,
    /// While this is true, files get the mark of a download.
    is_marked: bool,
    /// New on the later disk: the folder, the name and the size. They get the last records, so that
    /// all others keep theirs.
    new_files: Vec<(u64, String, u64)>,
}

impl Disk {
    fn new(now: u64) -> Disk {
        Disk {
            now,
            records: Vec::new(),
            next_record: 24,       // The ones before are NTFS's own.
            next_cluster: 1 << 20, // Far behind the Master File Table.
            random: 1,
            later: false,
            is_gone: false,
            is_marked: false,
            new_files: Vec::new(),
        }
    }

    /// Between these two, and always the same for the same disk.
    fn between(&mut self, from: f64, to: f64) -> f64 {
        self.random = self
            .random
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        from + (to - from) * ((self.random >> 33) as f64 / (1_u64 << 31) as f64)
    }

    /// Mostly small, sometimes large, as files are.
    fn size(&mut self, from: u64, to: u64) -> u64 {
        let part = self.between(0.0, 1.0);
        from + ((to - from) as f64 * part * part * part) as u64
    }

    fn date(&self, days_ago: f64) -> u64 {
        self.now.saturating_add_signed((-days_ago * DAY) as i64)
    }

    fn record(&mut self) -> u64 {
        self.next_record += 1;
        self.next_record - 1
    }

    fn folder(&mut self, parent: u64, name: &str, days_ago: f64) -> u64 {
        let record = self.record();
        self.folder_at(record, parent, name, days_ago);
        record
    }

    fn folder_at(&mut self, record: u64, parent: u64, name: &str, days_ago: f64) {
        if self.is_gone {
            return;
        }
        let date = self.date(days_ago);
        let name = file_name(1, reference(parent, 5), date, name, 3);
        let bytes = record_with(&[dates(date, date), name], 3, 0);
        self.records.push((record, bytes));
    }

    /// A file that appeared and was last changed this many days ago.
    fn file(&mut self, parent: u64, name: &str, size: u64, arrived: f64, modified: f64) {
        self.file_with(&[(parent, name)], size, (arrived, arrived), modified);
    }

    /// `created` is the file's own date and the one that is stored with its names.
    fn file_with(&mut self, names: &[(u64, &str)], size: u64, created: (f64, f64), modified: f64) {
        let record = self.record();
        self.file_at(record, names, size, created, modified);
    }

    fn file_at(
        &mut self,
        record: u64,
        names: &[(u64, &str)],
        size: u64,
        created: (f64, f64),
        modified: f64,
    ) {
        if self.is_gone {
            return;
        }
        let mut attributes = vec![dates(self.date(created.0), self.date(modified))];
        for (id, (parent, name)) in (1..).zip(names) {
            let parent = reference(*parent, 5);
            attributes.push(file_name(id, parent, self.date(created.1), name, 3));
        }
        let id = attributes.len() as u16;
        attributes.push(if size <= 300 {
            // So small that it is in the record itself.
            resident(DATA, id, "", &vec![0; size as usize])
        } else {
            let clusters = size.div_ceil(CLUSTER);
            let start = self.next_cluster;
            self.next_cluster += clusters;
            assert!(self.next_cluster * CLUSTER < DISK_SIZE, "the disk is full");
            let runs = [run(clusters as u32, start as i32), vec![0]].concat();
            non_resident(DATA, id, "", 0..clusters, &runs, size)
        });
        if self.is_marked {
            // As Windows writes it. In the record itself, so it takes no more space.
            let mark = b"[ZoneTransfer]\r\nZoneId=3\r\n";
            attributes.push(resident(DATA, id + 1, "Zone.Identifier", mark));
        }
        self.records.push((record, record_with(&attributes, 1, 0)));
    }

    fn ntfs_own(&mut self) {
        self.folder_at(ROOT, ROOT, ".", INSTALLED);
        let own = [
            (1, "$MFTMirr", 4 * KB),
            (2, "$LogFile", 64 * MB),
            (3, "$Volume", 0),
            (4, "$AttrDef", 2560),
            (6, "$Bitmap", DISK_SIZE / CLUSTER / 8),
            (7, "$Boot", 8 * KB),
            (10, "$UpCase", 128 * KB),
        ];
        for (record, name, size) in own {
            let date = INSTALLED;
            self.file_at(record, &[(ROOT, name)], size, (date, date), date);
        }
        self.folder_at(11, ROOT, "$Extend", INSTALLED);
        self.file(11, "$UsnJrnl", 34 * MB, INSTALLED, 0.0);
        // These grow and shrink with the computer's memory, not with anything that Alex does.
        self.file(ROOT, "pagefile.sys", 9 * GB + 512 * MB, INSTALLED, 0.3);
        self.file(ROOT, "hiberfil.sys", 6 * GB + 400 * MB, INSTALLED, 0.3);
        self.file(ROOT, "swapfile.sys", 16 * MB, INSTALLED, 0.3);
    }

    fn windows(&mut self) -> u64 {
        let windows = self.folder(ROOT, "Windows", INSTALLED);
        let system = self.folder(windows, "System32", INSTALLED);
        let store = self.folder(windows, "WinSxS", INSTALLED);
        for (folder, name, files, largest) in [
            (system, "part", 420, 70 * MB),
            (store, "component", 380, 160 * MB),
        ] {
            for number in 0..files {
                // Most came with Windows, the rest with an update every month.
                let month = self.between(0.0, 30.0).floor();
                let arrived = if month < 13.0 {
                    12.0 + month * 30.0
                } else {
                    INSTALLED
                };
                let size = self.size(8 * KB, largest);
                self.file(
                    folder,
                    &format!("{name}-{number:04}.dll"),
                    size,
                    arrived,
                    arrived,
                );
            }
        }
        // The same files under two names, as Windows does it. They take their space once.
        for number in 0..60 {
            let name = format!("shared-{number:02}.dll");
            let size = self.size(MB, 90 * MB);
            let date = (INSTALLED, INSTALLED);
            self.file_with(&[(system, &name), (store, &name)], size, date, INSTALLED);
        }
        let fonts = self.folder(windows, "Fonts", INSTALLED);
        for number in 0..120 {
            let size = self.size(40 * KB, 30 * MB);
            self.file(
                fonts,
                &format!("font-{number:03}.ttf"),
                size,
                INSTALLED,
                INSTALLED,
            );
        }
        let logs = self.folder(windows, "Logs", INSTALLED);
        for number in 0..90 {
            let date = f64::from(number) * 4.0 + 0.2;
            let size = self.size(10 * KB, 6 * MB);
            self.file(logs, &format!("setup-{number:03}.log"), size, date, date);
        }
        windows
    }

    /// These folders have their real names, so that the demo shows what a label looks like.
    fn update(&mut self, windows: u64) {
        let updates = self.folder(windows, "SoftwareDistribution", INSTALLED);
        let download = self.folder(updates, "Download", INSTALLED);
        for part in 0..12_u32 {
            let arrived = 4.3 - f64::from(part) / 1440.0;
            let size = 310 * MB + u64::from(part) * 7 * MB;
            self.file(
                download,
                &format!("update-{part:02}.cab"),
                size,
                arrived,
                arrived,
            );
        }
    }

    fn programs(&mut self) {
        let programs = self.folder(ROOT, "Program Files", INSTALLED);
        for (name, arrived, files, largest) in [
            ("Pellmell Office", 410.0, 150, 90 * MB),
            ("Corvane Video Editor", 188.0, 120, 160 * MB),
            ("Dapplewood Paint", 97.0, 80, 60 * MB),
            ("Quenby Backup", 301.0, 40, 30 * MB),
        ] {
            let folder = self.folder(programs, name, arrived);
            let data = self.folder(folder, "data", arrived);
            for number in 0..files {
                let size = self.size(20 * KB, largest);
                let (folder, name) = match number % 3 {
                    0 => (folder, format!("module-{number:03}.dll")),
                    _ => (data, format!("resource-{number:03}.bin")),
                };
                self.file(folder, &name, size, arrived, arrived);
            }
        }
    }

    fn games(&mut self) {
        let games = self.folder(ROOT, "Games", 266.0);
        for (name, arrived, parts, size) in [
            ("Brasslight Valley", 266.0, 36, 1100 * MB),
            ("Tidewick Hollow", 5.1, 48, 1290 * MB),
        ] {
            let folder = self.folder(games, name, arrived);
            let data = self.folder(folder, "data", arrived);
            // It takes a while to download.
            let minutes = |part: i32| arrived - f64::from(part) / 1440.0;
            for part in 0..parts {
                let size = size - self.size(0, 120 * MB);
                let date = minutes(part);
                self.file(data, &format!("world-{part:02}.pak"), size, date, date);
            }
            if self.later && arrived < 6.0 {
                let patch = [
                    ("patch-01.pak", 3 * GB + 120 * MB),
                    ("patch-02.pak", 1430 * MB),
                ];
                for (name, size) in patch {
                    self.new_files.push((data, name.into(), size));
                }
            }
            let sounds = self.folder(folder, "sound", arrived);
            for number in 0..70 {
                let size = self.size(MB, 40 * MB);
                let date = minutes(parts + number / 10);
                self.file(sounds, &format!("sound-{number:03}.ogg"), size, date, date);
            }
            self.file(folder, "game.exe", 96 * MB, arrived, arrived);
        }
    }

    fn alex(&mut self) {
        let users = self.folder(ROOT, "Users", INSTALLED);
        let alex = self.folder(users, "alex", INSTALLED);

        let documents = self.folder(alex, "Documents", INSTALLED);
        for topic in ["Letters", "School", "Taxes", "Recipes"] {
            let folder = self.folder(documents, topic, 400.0);
            for number in 0..95 {
                let arrived = self.between(0.4, 400.0);
                let modified = self.between(0.0, arrived);
                let size = self.size(200, 12 * MB);
                let kind = ["odt", "pdf", "txt"][number % 3];
                self.file(
                    folder,
                    &format!("{topic} {number:02}.{kind}"),
                    size,
                    arrived,
                    modified,
                );
            }
        }

        let pictures = self.folder(alex, "Pictures", INSTALLED);
        for (trip, arrived, photos) in [
            ("Garden", 380.0, 210),
            ("Mountains", 322.0, 340),
            ("Birthday", 204.0, 150),
            ("Lake", 131.0, 260),
            ("Autumn", 58.0, 190),
        ] {
            let folder = self.folder(pictures, trip, arrived);
            for number in 0..photos {
                // Copied from a camera in one go, some days after they were taken.
                let taken = arrived + self.between(1.0, 9.0);
                let size = 18 * MB + self.size(0, 34 * MB);
                let copied = arrived - f64::from(number) / 86_400.0;
                self.file(folder, &format!("IMG_{number:04}.raw"), size, copied, taken);
            }
        }

        let music = self.folder(alex, "Music", 390.0);
        for album in 1..=24 {
            let arrived = self.between(20.0, 390.0);
            let folder = self.folder(music, &format!("Album {album:02}"), arrived);
            for track in 1..=12 {
                let size = 22 * MB + self.size(0, 30 * MB);
                self.file(folder, &format!("{track:02}.flac"), size, arrived, arrived);
            }
        }

        let videos = self.folder(alex, "Videos", INSTALLED);
        let projects = self.folder(videos, "Projects", 180.0);
        for number in 1..=22 {
            let arrived = self.between(15.0, 180.0);
            let size = 600 * MB + self.size(0, 2600 * MB);
            self.file(
                projects,
                &format!("take {number:02}.mov"),
                size,
                arrived,
                arrived,
            );
        }
        let phone = self.folder(videos, "From my phone", 3.2);
        for number in 1..=84 {
            let filmed = self.between(4.0, 300.0);
            let size = 140 * MB + self.size(0, 1300 * MB);
            let copied = 3.2 - f64::from(number) / 2880.0;
            self.file(phone, &format!("VID_{number:04}.mp4"), size, copied, filmed);
        }
        if self.later {
            for number in 85..=90 {
                let size = 210 * MB + (number - 85) * 37 * MB;
                self.new_files
                    .push((phone, format!("VID_{number:04}.mp4"), size));
            }
        }

        let downloads = self.folder(alex, "Downloads", INSTALLED);
        for number in 0..130 {
            let arrived = self.between(0.5, 400.0);
            let size = self.size(50 * KB, 900 * MB);
            let kind = ["zip", "pdf", "exe", "iso"][number % 4];
            // Some large ones were deleted.
            self.is_gone = self.later && kind == "iso" && number < 40;
            // Some came with a program that sets no mark, as many do.
            self.is_marked = number % 5 != 0;
            self.file(
                downloads,
                &format!("download-{number:03}.{kind}"),
                size,
                arrived,
                arrived,
            );
            self.is_gone = false;
            self.is_marked = false;
        }
        // Unzipping sets the dates back to those in the archive, years before this disk was used. Windows
        // gives the files the mark of the archive.
        let photos = self.folder(downloads, "old family photos", 2.3);
        for number in 1..=340 {
            let taken = self.between(3400.0, 4100.0);
            let size = 26 * MB + self.size(0, 90 * MB);
            let name = format!("scan {number:03}.tif");
            let unzipped = 2.3 - f64::from(number) / 86_400.0;
            self.is_marked = true;
            self.file_with(&[(photos, &name)], size, (taken, unzipped), taken);
            self.is_marked = false;
        }

        let data = self.folder(alex, "AppData", INSTALLED);
        let local = self.folder(data, "Local", INSTALLED);
        let app = self.folder(local, "Inkwren", 133.0);
        for version in 0..8 {
            // A new one every 19 days, the last one yesterday.
            let arrived = 1.2 + f64::from(7 - version) * 19.0;
            // It deleted the oldest one, with everything in it.
            self.is_gone = self.later && version == 0;
            let folder = self.folder(app, &format!("app-2.{version}.0"), arrived);
            self.file(folder, "Inkwren.exe", 171 * MB, arrived, arrived);
            self.file(folder, "resources.pak", 388 * MB, arrived, arrived);
            for number in 0..14 {
                let size = self.size(MB, 12 * MB);
                self.file(
                    folder,
                    &format!("library-{number:02}.dll"),
                    size,
                    arrived,
                    arrived,
                );
            }
            self.is_gone = false;
        }
        let temp = self.folder(local, "Temp", INSTALLED);
        for number in 0..110 {
            let age = self.between(0.0, 1.0);
            let arrived = 0.05 + age * age * 120.0;
            let size = self.size(1, 14 * MB);
            self.file(temp, &format!("tmp{number:04}.tmp"), size, arrived, arrived);
        }
        let mail = self.folder(local, "Mail", 405.0);
        let size = if self.later {
            2 * GB + 910 * MB
        } else {
            3 * GB + 640 * MB
        };
        self.file(mail, "archive.mbox", size, 405.0, 0.2);

        // The clock of this camera is most of a year ahead, so nobody can tell how old these are.
        let camera = self.folder(pictures, "Action camera", 240.0);
        for number in 1..=40 {
            let filmed = -120.0 - f64::from(number);
            let size = 40 * MB + self.size(0, 50 * MB);
            self.file(camera, &format!("GO{number:04}.mp4"), size, 240.0, filmed);
        }
    }

    fn finish(mut self) -> Vec<u8> {
        // A minute ago.
        let new_files = std::mem::take(&mut self.new_files);
        for (folder, name, size) in new_files {
            self.file(folder, &name, size, 0.0007, 0.0007);
        }
        let count = self.next_record.next_multiple_of(4);
        let clusters = count / 4;
        let runs = [run(clusters as u32, MFT_CLUSTER as i32), vec![0]].concat();
        let date = self.date(INSTALLED);
        let table = [
            dates(date, date),
            file_name(1, reference(ROOT, 5), date, "$MFT", 3),
            non_resident(DATA, 2, "", 0..clusters, &runs, count * RECORD_SIZE as u64),
        ];
        self.records.push((0, record_with(&table, 1, 0)));
        let mut image = large_image(count, &self.records);
        put(&mut image, 40, &(DISK_SIZE / 512).to_le_bytes());
        image
    }
}
