use whatfilled_ntfs::Entry;

use crate::Sum;

/// What kind of file something is, by the ending of its name. (`Kind` is taken: in `crates/view`, it
/// is the kind of a block on the map.)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Videos,
    Pictures,
    Sound,
    Documents,
    Archives,
    Programs,
    VirtualDisks,
    /// Everything that is not clear.
    Other,
}

/// The longest ending that [`by_ending`] knows.
const LONGEST: usize = 10;

/// What an ending says about a file. It must be in small letters.
///
/// - An ending is only here if nearly every file with it is of that kind.
/// - Endings that are rare, or whose files are always small, are left out. They change nothing.
///
/// Left out because they are not clear:
/// - `sys`: drivers, but also the hibernation file and the page file, which are much larger.
/// - `ts` and `mts`: video, or source code.
/// - `bin`, `dat`, `data`, `db`, `bak`, `tmp`, `log`, `cache`: can be anything.
/// - `bundle`: games, source code and others.
/// - `txt`, `csv`, `json`, `xml`: written by people or, when they are large, mostly by programs.
/// - `obj`: part of a program, or a 3D model.
/// - `raw`: a picture, sound, or a disk.
/// - `dds`, `wem`, `bnk`: pictures and sound, but as parts of games.
/// - `pst`, `ost`: mail, which is none of these kinds.
///
/// This is a `match` and not a list, because it is asked for every file on the drive, and that takes
/// little more than half of the time. The compiler warns if an ending is here twice.
fn by_ending(ending: &[u8]) -> Category {
    match ending {
        b"mp4" | b"mkv" | b"mov" | b"avi" | b"webm" | b"wmv" | b"m4v" | b"mpg" | b"mpeg"
        | b"m2ts" | b"vob" | b"flv" => Category::Videos,

        b"jpg" | b"jpeg" | b"png" | b"gif" | b"bmp" | b"tif" | b"tiff" | b"webp" | b"heic"
        | b"avif" | b"psd" | b"psb" => Category::Pictures,
        // From cameras.
        b"dng" | b"cr2" | b"cr3" | b"nef" | b"arw" | b"orf" | b"rw2" | b"raf" => Category::Pictures,

        b"mp3" | b"flac" | b"wav" | b"m4a" | b"m4b" | b"aac" | b"ogg" | b"opus" | b"wma"
        | b"aif" | b"aiff" => Category::Sound,

        b"pdf" | b"doc" | b"docx" | b"xls" | b"xlsx" | b"ppt" | b"pptx" | b"odt" | b"ods"
        | b"odp" | b"epub" => Category::Documents,

        b"zip" | b"7z" | b"rar" | b"tar" | b"gz" | b"tgz" | b"xz" | b"bz2" | b"zst" | b"cab"
        | b"iso" | b"img" | b"wim" | b"esd" => Category::Archives,

        b"exe" | b"dll" | b"msi" | b"msp" | b"msix" | b"msixbundle" | b"appx" | b"appxbundle"
        | b"apk" | b"jar" | b"vsix" | b"asar" => Category::Programs,
        // Parts of programs, and what is left from building them.
        b"so" | b"pyd" | b"node" | b"lib" | b"rlib" | b"rmeta" | b"o" | b"pdb" => {
            Category::Programs
        }
        // Mostly games. "pak" is also in browsers.
        b"pak" | b"vpk" | b"ucas" | b"uasset" | b"ubulk" | b"assets" | b"ress" | b"rpf"
        | b"forge" | b"bsa" | b"ba2" | b"psarc" => Category::Programs,

        b"vhdx" | b"vhd" | b"avhdx" | b"vmdk" | b"vdi" | b"qcow2" => Category::VirtualDisks,

        _ => Category::Other,
    }
}

impl Category {
    /// All of them, in no meaningful order, but with [`Category::Other`] last.
    pub const ALL: [Category; 8] = [
        Category::Videos,
        Category::Pictures,
        Category::Sound,
        Category::Documents,
        Category::Archives,
        Category::Programs,
        Category::VirtualDisks,
        Category::Other,
    ];

    /// In plain words.
    pub fn words(self) -> &'static str {
        match self {
            Category::Videos => "Videos",
            Category::Pictures => "Pictures",
            Category::Sound => "Music and sound",
            Category::Documents => "Documents",
            Category::Archives => "Archives and disk images",
            Category::Programs => "Programs and games",
            Category::VirtualDisks => "Virtual disks",
            Category::Other => "Other",
        }
    }

    /// What a file with this name is. Only the ending counts: nothing looks into the file, so this
    /// can be wrong.
    pub fn of_name(name: &str) -> Category {
        let Some(ending) = ending(name) else {
            return Category::Other;
        };
        let mut small = [0; LONGEST];
        let Some(small) = small.get_mut(..ending.len()) else {
            return Category::Other;
        };
        small.copy_from_slice(ending.as_bytes());
        // Windows compares names without regard to capitals. All endings have only plain letters.
        small.make_ascii_lowercase();
        by_ending(small)
    }

    /// The same for a file on the drive. One with several names goes by the first.
    pub(crate) fn of(file: &Entry) -> Category {
        let name = file.names.first();
        name.map_or(Category::Other, |name| Category::of_name(&name.text))
    }
}

/// What stands after the last dot of a name. `None` if that is nothing, and for names that start with
/// a dot: `.gitignore` is no ending, and the `._clip.mp4` that a Mac leaves behind is no video.
pub fn ending(name: &str) -> Option<&str> {
    let (before, ending) = name.rsplit_once('.')?;
    let is_one = !before.is_empty() && !name.starts_with('.') && !ending.is_empty();
    is_one.then_some(ending)
}

/// Adds up files by what they are. Every category is there, also without any files.
pub(crate) fn add_up(files: impl Iterator<Item = (Category, u64)>) -> [(Category, Sum); 8] {
    let mut sums = Category::ALL.map(|category| (category, Sum::default()));
    for (category, bytes) in files {
        // The order of `ALL` is the one of the enum. A test checks that.
        if let Some((_, sum)) = sums.get_mut(category as usize) {
            sum.add(bytes);
        }
    }
    sums
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_of_each() {
        for (name, expected) in [
            ("holiday.mp4", Category::Videos),
            ("IMG_0001.jpg", Category::Pictures),
            ("song.flac", Category::Sound),
            ("letter.docx", Category::Documents),
            ("backup.tar.gz", Category::Archives),
            ("setup.exe", Category::Programs),
            ("world-01.pak", Category::Programs),
            ("ext4.vhdx", Category::VirtualDisks),
            ("notes.xyz", Category::Other),
        ] {
            assert_eq!(Category::of_name(name), expected, "{name}");
        }
    }

    #[test]
    fn capitals_do_not_matter() {
        for name in ["a.mp4", "a.MP4", "A.Mp4"] {
            assert_eq!(Category::of_name(name), Category::Videos, "{name}");
        }
        // Windows does not take these for the same letters either.
        assert_eq!(Category::of_name("a.m\u{212A}v"), Category::Other);
        assert_eq!(Category::of_name("a.i\u{17F}o"), Category::Other);
    }

    #[test]
    fn only_the_last_ending_counts() {
        for (name, expected) in [
            ("film.mp4.zip", Category::Archives),
            ("film.zip.mp4", Category::Videos),
            ("film.mp4.part", Category::Other),
            ("a b. c.mp4", Category::Videos),
            ("日本語.mp4", Category::Videos),
        ] {
            assert_eq!(Category::of_name(name), expected, "{name}");
        }
    }

    #[test]
    fn strange_names_are_other() {
        for name in [
            "",
            ".",
            "..",
            "...",
            "mp4",
            ".mp4",
            "..mp4",
            ".hidden.mp4",
            "._clip.mp4",
            "a.",
            "a.mp4.",
            "a.mp4 ",
            "a. mp4",
            "a.mp4\0",
            "a.mp4\n",
            "a.\u{202E}mp4",
            "a.mp4\u{FFFD}",
            "a.mp４",
            "a.日本語",
            "$MFT",
            // As in a path: only names are asked for.
            r"a.mp4\b",
        ] {
            assert_eq!(Category::of_name(name), Category::Other, "{name:?}");
        }
        assert_eq!(Category::of_name(&".".repeat(1 << 20)), Category::Other);
        let long = format!("a.{}", "mp4".repeat(1 << 20));
        assert_eq!(Category::of_name(&long), Category::Other);
        let long = format!("{}.mp4", "a.".repeat(1 << 20));
        assert_eq!(Category::of_name(&long), Category::Videos);
    }

    #[test]
    fn the_list_itself() {
        // Read from this file, so that a new ending can't be forgotten here.
        let source = include_str!("categories.rs");
        let start = source.find("match ending {").unwrap();
        let list = &source[start..start + source[start..].find("_ =>").unwrap()];
        let lines = || list.lines().filter(|line| !line.trim().starts_with("//"));
        // What stands between quotes is every second piece.
        let endings = || lines().flat_map(|line| line.split('"').skip(1).step_by(2));
        assert!(endings().count() > 80);
        for (at, ending) in endings().enumerate() {
            let is_plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
            assert!(!ending.is_empty() && ending.chars().all(is_plain));
            assert!(!endings().take(at).any(|other| other == ending), "{ending}");
            // It is found, so it is not longer than `LONGEST`.
            for name in [
                format!("a.{ending}"),
                format!("A.{}", ending.to_uppercase()),
            ] {
                assert_ne!(Category::of_name(&name), Category::Other, "{name}");
            }
        }
        assert_eq!(endings().map(str::len).max(), Some(LONGEST));
    }

    #[test]
    fn each_sum_is_for_the_right_one() {
        assert_eq!(size_of::<Category>(), 1);
        for (at, category) in Category::ALL.into_iter().enumerate() {
            assert_eq!(category as usize, at);
            let sums = add_up([(category, 7), (category, 3)].into_iter());
            for (other, sum) in sums {
                let expected = if other == category { (2, 10) } else { (0, 0) };
                assert_eq!((sum.files, sum.bytes), expected, "{category:?}");
            }
        }
    }
}
