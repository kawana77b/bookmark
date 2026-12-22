use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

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
