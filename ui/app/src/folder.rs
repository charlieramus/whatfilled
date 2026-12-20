//! WebView2 can't work without a folder of its own on the disk. It gets one among the temporary
//! files, which is removed when the window closes.

use std::collections::hash_map::RandomState;
use std::fs::{self, File, OpenOptions};
use std::hash::{BuildHasher, Hasher};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

const PREFIX: &str = "whatfilled-window-";
/// Nobody else can open this file while its window is open, so it shows which folders are in use.
const IN_USE: &str = "in-use";
/// WebView2's programs go on for a moment after the window is gone.
const PATIENCE: Duration = Duration::from_secs(10);

/// A folder that is removed with everything in it when this is dropped.
pub struct BrowserFolder {
    path: PathBuf,
    in_use: Option<File>,
}

impl BrowserFolder {
    /// Makes a new one, and removes those of windows that had no chance to do it themselves.
    pub fn create() -> io::Result<Self> {
        Self::create_in(&std::env::temp_dir())
    }

    fn create_in(parent: &Path) -> io::Result<Self> {
        remove_old(parent);
        let mut attempts = 0;
        loop {
            let name = format!(
                "{PREFIX}{:016x}",
                RandomState::new().build_hasher().finish()
            );
            let path = parent.join(name);
            let in_use = fs::create_dir(&path).and_then(|()| lock(&path));
            match in_use {
                Ok(file) => {
                    return Ok(BrowserFolder {
                        path,
                        in_use: Some(file),
                    });
                }
                Err(error) if attempts == 10 => return Err(error),
                Err(_) => attempts += 1,
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for BrowserFolder {
    fn drop(&mut self) {
        self.in_use = None;
        let start = Instant::now();
        while fs::remove_dir_all(&self.path).is_err()
            && self.path.exists()
            && start.elapsed() < PATIENCE
        {
            sleep(Duration::from_millis(100));
        }
    }
}

fn lock(folder: &Path) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(0)
        .open(folder.join(IN_USE))
}

/// Leaves the folders of windows that are still open.
fn remove_old(parent: &Path) {
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        let is_ours = entry.file_name().to_string_lossy().starts_with(PREFIX)
            && entry.file_type().is_ok_and(|kind| kind.is_dir()); // Not a link to elsewhere.
        if is_ours && lock(&entry.path()).is_ok() {
            let _ = fs::remove_dir_all(entry.path()); // If it fails, the next window tries again.
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_go_away_but_not_while_they_are_in_use() {
        let parent = std::env::temp_dir().join(format!("wf-test-{}", std::process::id()));
        fs::create_dir(&parent).unwrap();

        // Left behind by a window that crashed, and something that isn't ours.
        let left = parent.join(format!("{PREFIX}left"));
        fs::create_dir_all(left.join("EBWebView")).unwrap();
        fs::write(left.join("EBWebView").join("file"), "x").unwrap();
        let other = parent.join("other");
        fs::create_dir(&other).unwrap();

        let first = BrowserFolder::create_in(&parent).unwrap();
        assert!(!left.exists());
        let second = BrowserFolder::create_in(&parent).unwrap();
        assert!(first.path().exists());
        assert_ne!(first.path(), second.path());

        fs::write(first.path().join("file"), "x").unwrap();
        let path = first.path().to_path_buf();
        drop(first);
        assert!(!path.exists());
        drop(second);
        assert!(other.exists());
        fs::remove_dir(&other).unwrap();
        fs::remove_dir(&parent).unwrap(); // Fails if anything else is left.
    }
}
