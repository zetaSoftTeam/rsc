//! A settings file copied beside itself before another takes its place: one of an earlier version,
//! or one that does not read as settings.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Why a file is copied beside itself, which its copy's name tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aside {
    /// Of an earlier version: ".old".
    Earlier,
    /// Not read as settings: ".bad".
    Unreadable,
}

impl Aside {
    fn suffix(self) -> &'static str {
        match self {
            Self::Earlier => "old",
            Self::Unreadable => "bad",
        }
    }

    /// The file at `path` copied beside it, and where; `None` when there is no file any more.
    pub fn copy(self, path: &Path) -> io::Result<Option<PathBuf>> {
        match fs::read(path) {
            Ok(bytes) => self.keep(path, &bytes).map(Some),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// `bytes`, those of the file at `path`, written beside it and on the disk: where. A copy cut
    /// short, by a full disk, is not left there.
    pub(super) fn keep(self, path: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
        let kept = free_beside(path, self.suffix());
        let mut file = fs::File::create_new(&kept)?;
        if let Err(error) = file.write_all(bytes).and_then(|()| file.sync_all()) {
            drop(file);
            #[expect(clippy::let_underscore_must_use, reason = "the failure told is the copy's; what is left of it harms nothing")]
            let _ = fs::remove_file(&kept);
            return Err(error);
        }
        Ok(kept)
    }
}

/// `path` with `.suffix` after its whole name: "settings.json.bad".
pub(super) fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

/// `path` with a suffix, the first such name no file bears: ".old", then ".old-2", ".old-3"; the
/// same for ".bad".
fn free_beside(path: &Path, suffix: &str) -> PathBuf {
    let first = beside(path, suffix);
    if !first.exists() {
        return first;
    }
    (2..u32::MAX).map(|n| beside(path, &format!("{suffix}-{n}"))).find(|name| !name.exists()).unwrap_or(first)
}
