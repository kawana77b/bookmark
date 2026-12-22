use std::borrow::Cow;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct Directory {
    pub id: i64,
    pub path: PathBuf,
}

impl Directory {
    /// Checks whether the path is available as a directory.
    pub fn exists(&self) -> bool {
        self.path.is_dir()
    }

    /// Checks whether the directory is definitely gone.
    /// It is not considered missing if its state is unknown, e.g. due to insufficient permissions.
    pub fn is_missing(&self) -> bool {
        match fs::metadata(&self.path) {
            Ok(m) => !m.is_dir(),
            Err(e) => matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory),
        }
    }
}

/// Converts a path to the bytes exchanged with the database and peco.
/// On Unix, paths that are not valid UTF-8 are kept as is.
#[cfg(unix)]
pub fn path_to_bytes(path: &Path) -> Cow<'_, [u8]> {
    use std::os::unix::ffi::OsStrExt;
    Cow::Borrowed(path.as_os_str().as_bytes())
}

#[cfg(not(unix))]
pub fn path_to_bytes(path: &Path) -> Cow<'_, [u8]> {
    match path.to_string_lossy() {
        Cow::Borrowed(s) => Cow::Borrowed(s.as_bytes()),
        Cow::Owned(s) => Cow::Owned(s.into_bytes()),
    }
}

/// The inverse of `path_to_bytes`.
#[cfg(unix)]
pub fn path_from_bytes(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

#[cfg(not(unix))]
pub fn path_from_bytes(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn directory(path: PathBuf) -> Directory {
        Directory { id: 1, path }
    }

    #[test]
    fn directory_state() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("file");
        fs::write(&file, "").unwrap();

        for (name, path, exists, missing) in [
            ("directory", tmp.path().to_path_buf(), true, false),
            ("not found", tmp.path().join("none"), false, true),
            ("file", file.clone(), false, true),
            ("below a file", file.join("sub"), false, true),
        ] {
            let d = directory(path);
            assert_eq!(d.exists(), exists, "exists: {name}");
            assert_eq!(d.is_missing(), missing, "is_missing: {name}");
        }
    }

    // A directory that is merely inaccessible is not considered missing
    #[cfg(unix)]
    #[test]
    fn inaccessible_directory_is_not_missing() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let parent = tmp.path().join("parent");
        let dir = parent.join("dir");
        fs::create_dir_all(&dir).unwrap();
        fs::set_permissions(&parent, fs::Permissions::from_mode(0o000)).unwrap();

        // Root bypasses permissions, so the inaccessible state cannot be reproduced
        let accessible = fs::metadata(&dir).is_ok();
        let missing = directory(dir).is_missing();
        fs::set_permissions(&parent, fs::Permissions::from_mode(0o755)).unwrap();

        if accessible {
            eprintln!("skipped: requires a non-root user");
            return;
        }
        assert!(!missing);
    }
}
