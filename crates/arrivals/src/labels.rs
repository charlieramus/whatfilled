use whatfilled_ntfs::Listing;

/// Stands for any one name, such as the folder of a user.
const ANY: &str = "*";

/// Places from the top of the drive, and what is there. Each one covers everything in it.
///
/// - Every entry has a page by its maker that says so. Without one, there is no entry.
/// - It only says what something is. It never gives advice, such as whether it can be deleted.
/// - It must be understood by somebody who knows no Windows terms.
const LABELS: &[(&str, &str)] = &[
    // https://learn.microsoft.com/en-us/troubleshoot/windows-client/setup-upgrade-and-drivers/disable-and-re-enable-hibernation
    ("hiberfil.sys", "Windows hibernation file"),
    // https://learn.microsoft.com/en-us/troubleshoot/windows-client/performance/introduction-to-the-page-file
    ("pagefile.sys", "Windows page file, used as extra memory"),
    // https://techcommunity.microsoft.com/blog/askperf/windows-8--windows-server-2012-the-new-swap-file/375155
    ("swapfile.sys", "Windows swap file, for paused apps"),
    // https://devblogs.microsoft.com/oldnewthing/20031120-00/?p=41753
    (
        "System Volume Information",
        "Restore points and other Windows data",
    ),
    // https://learn.microsoft.com/en-us/troubleshoot/windows-client/shell-experience/recycle-bin-corrupted
    ("$Recycle.Bin", "Recycle Bin"),
    // https://support.microsoft.com/en-us/windows/deployment/install-upgrade/delete-your-previous-version-of-windows
    ("Windows.old", "Previous version of Windows"),
    // https://learn.microsoft.com/en-us/windows/deployment/upgrade/setupdiag
    ("$WINDOWS.~BT", "Windows upgrade files"),
    // https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/manage-the-component-store
    (r"Windows\WinSxS", "Parts of Windows and its updates"),
    // https://learn.microsoft.com/en-us/troubleshoot/windows-client/installing-updates-features-roles/additional-resources-for-windows-update
    (r"Windows\SoftwareDistribution", "Windows Update files"),
    // https://learn.microsoft.com/en-us/troubleshoot/sql/database-engine/install/windows/restore-missing-windows-installer-cache-files
    (r"Windows\Installer", "Setup files of installed programs"),
    // https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger/kernel-memory-dump
    (r"Windows\MEMORY.DMP", "Memory saved when Windows crashed"),
    // https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger/kernel-live-dump-code-reference
    (
        r"Windows\LiveKernelReports",
        "Memory saved after a Windows error",
    ),
    // For both: https://learn.microsoft.com/en-us/defender-endpoint/defender-endpoint-exclusions-common-mistakes
    (r"Windows\Temp", "Temporary files of the system"),
    (r"Users\*\AppData\Local\Temp", "Temporary files of programs"),
    // https://learn.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps
    (
        r"Users\*\AppData\Local\CrashDumps",
        "Memory saved when programs crashed",
    ),
    // The default of distributionInstallPath: https://learn.microsoft.com/en-us/windows/wsl/wsl-config
    (r"Users\*\AppData\Local\wsl", "Linux on Windows (WSL)"),
    // https://learn.microsoft.com/en-us/windows/wsl/wsl2-mount-disk
    (
        r"Users\*\AppData\Local\Packages\*\LocalState\ext4.vhdx",
        "Linux on Windows (WSL)",
    ),
    // For all three: https://docs.docker.com/desktop/settings-and-maintenance/backup-and-restore/
    (
        r"Users\*\AppData\Local\Docker\wsl\disk",
        "Docker containers and images",
    ),
    (
        r"Users\*\AppData\Local\Docker\vm-data",
        "Docker containers and images",
    ),
    (
        r"ProgramData\DockerDesktop\vm-data",
        "Docker containers and images",
    ),
    // https://chromium.googlesource.com/chromium/src/+/HEAD/docs/user_data_dir.md
    (
        r"Users\*\AppData\Local\Google\Chrome\User Data",
        "Google Chrome browsing data",
    ),
    // https://learn.microsoft.com/en-us/deployedge/edge-learnmore-create-user-directory-vars
    (
        r"Users\*\AppData\Local\Microsoft\Edge\User Data",
        "Microsoft Edge browsing data",
    ),
    // The "profile local directory": https://firefox-source-docs.mozilla.org/toolkit/profile/index.html
    // Its place: https://github.com/mozilla-firefox/firefox/blob/main/toolkit/xre/nsXREDirProvider.cpp
    (
        r"Users\*\AppData\Local\Mozilla\Firefox\Profiles",
        "Firefox cache",
    ),
    // https://devblogs.microsoft.com/setup/redirect-the-package-cache-using-registry-based-policy/
    (
        r"ProgramData\Package Cache",
        "Setup files kept by installers",
    ),
    // https://help.steampowered.com/en/faqs/view/4BD4-4528-6B2E-8327
    (r"Program Files (x86)\Steam\steamapps", "Games from Steam"),
    // What it is: https://microsoft.github.io/DirectX-Specs/d3d/ShaderCache.html
    // Its place, and the three of AMD: https://gpuopen.com/learn/ryzen-performance/
    (
        r"Users\*\AppData\Local\D3DSCache",
        "Graphics cache of Windows (DirectX)",
    ),
    (
        r"Users\*\AppData\Local\AMD\DxCache",
        "Graphics cache of the AMD driver",
    ),
    (
        r"Users\*\AppData\Local\AMD\GLCache",
        "Graphics cache of the AMD driver",
    ),
    (
        r"Users\*\AppData\Local\AMD\VkCache",
        "Graphics cache of the AMD driver",
    ),
];

/// A few words that say what a well-known file or folder is, such as "Windows hibernation file".
/// `None` for most paths, and for a folder that only contains a well-known one.
///
/// `path` has no drive letter, as [`Listing::paths`] gives it.
/// Only the place counts, so this can be wrong on an unusual setup: always show the path too.
pub fn label(path: &str) -> Option<&'static str> {
    deepest(LABELS, path)
}

/// The [`label`] of a file or folder, by its position in [`Listing::entries`]. A file with several names
/// gets the first label that one of them has.
pub fn label_of(listing: &Listing, at: usize) -> Option<&'static str> {
    let entry = listing.entries.get(at)?;
    listing.paths(entry).find_map(|path| label(&path))
}

fn deepest<'a>(labels: &[(&str, &'a str)], path: &str) -> Option<&'a str> {
    if parts(path).any(str::is_empty) {
        return None;
    }
    let around = labels.iter().filter(|(place, _)| covers(place, path));
    let (_, label) = around.max_by_key(|(place, _)| parts(place).count())?;
    Some(label)
}

/// Whether the path is this place or something in it.
fn covers(place: &str, path: &str) -> bool {
    let mut path = parts(path);
    // Windows compares names without regard to capitals. All places have only plain letters.
    parts(place).all(|name| {
        path.next()
            .is_some_and(|part| name == ANY || part.eq_ignore_ascii_case(name))
    })
}

fn parts(path: &str) -> impl Iterator<Item = &str> {
    path.split('\\')
}

#[cfg(test)]
mod tests {
    use super::*;

    const HIBERNATION: Option<&str> = Some("Windows hibernation file");
    const TEMPORARY: Option<&str> = Some("Temporary files of programs");

    #[test]
    fn capitals_do_not_matter() {
        for path in ["hiberfil.sys", "HIBERFIL.SYS", "Hiberfil.Sys"] {
            assert_eq!(label(path), HIBERNATION, "{path}");
        }
        assert_eq!(label(r"users\ALEX\appdata\LOCAL\temp"), TEMPORARY);
        // Windows does not take these for the same letters either.
        assert_eq!(label("pagefile.\u{17F}ys"), None);
        assert_eq!(label("\u{212A}iberfil.sys"), None);
    }

    #[test]
    fn covers_everything_in_a_folder() {
        let store = label(r"Windows\WinSxS");
        assert!(store.is_some());
        assert_eq!(label(r"Windows\WinSxS\amd64_x\a.dll"), store);
    }

    #[test]
    fn the_deepest_one_wins() {
        let labels = [(r"a\b", "b"), (r"a\b\*\d", "d"), ("a", "a")];
        for (path, expected) in [
            ("a", "a"),
            (r"a\x", "a"),
            (r"a\b\c", "b"),
            (r"a\b\c\d", "d"),
            (r"a\b\c\d\e", "d"),
        ] {
            assert_eq!(deepest(&labels, path), Some(expected), "{path}");
        }
    }

    #[test]
    fn a_folder_above_has_none() {
        for path in [
            "Windows",
            "ProgramData",
            "Users",
            r"Users\alex",
            r"Users\alex\AppData\Local",
            r"Users\alex\AppData\Local\Packages\Linux\LocalState",
            r"Users\alex\AppData\Local\Docker",
        ] {
            assert_eq!(label(path), None, "{path}");
        }
        // Here, every folder above a known place.
        for (place, _) in LABELS {
            let path = place.replace(ANY, "alex");
            for (end, _) in path.match_indices('\\') {
                assert_eq!(label(&path[..end]), None, "{path}");
            }
        }
    }

    #[test]
    fn the_same_name_in_another_place_has_none() {
        for path in [
            r"stuff\hiberfil.sys",
            r"Windows\hiberfil.sys",
            "hiberfil.sys.bak",
            "hiberfil",
            "Windows.old2",
            r"Windows2\WinSxS",
            r"backup\Windows\WinSxS",
            "WinSxS",
            r"<unknown location>\Windows\WinSxS",
            r"Users\alex\Temp",
            r"AppData\Local\Temp",
        ] {
            assert_eq!(label(path), None, "{path}");
        }
        // Inside the old Windows, that one is the known place.
        assert_eq!(label(r"Windows.old\Windows\WinSxS"), label("Windows.old"));
    }

    #[test]
    fn any_user() {
        for user in ["alex", "Žluťoučký kůň", "日本語", "*", "a b.c"] {
            let path = format!(r"Users\{user}\AppData\Local\Temp\x.tmp");
            assert_eq!(label(&path), TEMPORARY, "{path}");
        }
        // Exactly one name, not none and not two.
        assert_eq!(label(r"Users\AppData\Local\Temp"), None);
        assert_eq!(label(r"Users\a\b\AppData\Local\Temp"), None);
    }

    #[test]
    fn hostile_names() {
        for path in [
            "",
            "\\",
            r"\hiberfil.sys",
            r"hiberfil.sys\",
            r"Windows\\WinSxS",
            r"Windows\WinSxS\\a",
            r"Users\\AppData\Local\Temp",
            "hiberfil.sys\0",
            "hiberfil.sys ",
            "\u{202E}hiberfil.sys",
            "hiberfil\u{FFFD}.sys",
            "hiberfil.sys\n",
            "Windows/WinSxS",
            r"*\*\*\*\*",
        ] {
            assert_eq!(label(path), None, "{path:?}");
        }
        assert_eq!(label(&"a".repeat(1 << 20)), None);
        assert_eq!(label(&"\\".repeat(1 << 20)), None);
        assert_eq!(label(&r"a\".repeat(1 << 20)), None);
        let deep = format!(r"Windows\WinSxS{}", r"\a".repeat(1 << 20));
        assert_eq!(label(&deep), label(r"Windows\WinSxS"));
    }

    #[test]
    fn the_list_itself() {
        const ADVICE: &[&str] = &[
            "safe",
            "delete",
            "remove",
            "clean",
            "clear",
            "free",
            "junk",
            "unneeded",
            "unused",
            "useless",
            "unnecessary",
            "needed",
            "need",
            "can",
            "can't",
            "may",
            "must",
            "should",
            "keep",
            "don't",
            "never",
            "important",
            "careful",
            "old",
            "you",
            "your",
        ];
        for (at, (place, label)) in LABELS.iter().enumerate() {
            // Short, and in plain letters, so that it can't change what a terminal shows.
            assert!((1..=40).contains(&label.len()), "{label}");
            assert!(label.chars().all(|c| c == ' ' || c.is_ascii_graphic()));
            let words = label.split(|c: char| !c.is_alphanumeric() && c != '\'');
            for word in words {
                assert!(!ADVICE.contains(&&*word.to_lowercase()), "{label}");
            }
            assert!(place.is_ascii() && parts(place).all(|part| !part.is_empty()));
            // Each place is there once, and is found.
            let earlier = LABELS.iter().take(at);
            assert!(!{ earlier }.any(|(other, _)| other.eq_ignore_ascii_case(place)));
            assert_eq!(super::label(&place.replace(ANY, "any")), Some(*label));
        }
    }
}
