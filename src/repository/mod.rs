use std::path::Path;

use rusqlite::types::ValueRef;
use rusqlite::{Connection, OptionalExtension, Result, Row};

use crate::model::Directory;
use crate::path::{path_from_bytes, path_to_bytes};

pub struct DirectoryRepository {
    conn: Connection,
}

impl DirectoryRepository {
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }

    /// Returns all directories, shortest path first.
    pub fn find_all(&self) -> Result<Vec<Directory>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, path FROM directories ORDER BY length(CAST(path AS BLOB)), id")?;

        let rows = stmt.query_map([], from_row)?;
        rows.collect()
    }

    /// Returns the directory whose path matches.
    pub fn find_by_path(&self, path: &Path) -> Result<Option<Directory>> {
        self.conn
            .query_row(
                "SELECT id, path FROM directories WHERE path = ?1 LIMIT 1",
                [ValueRef::Text(&path_to_bytes(path))],
                from_row,
            )
            .optional()
    }

    pub fn add(&self, path: &Path) -> Result<()> {
        self.conn.execute(
            "INSERT INTO directories (path, created_at)
             VALUES (?1, strftime('%Y-%m-%d %H:%M:%f+00:00', 'now'))",
            [ValueRef::Text(&path_to_bytes(path))],
        )?;

        Ok(())
    }

    pub fn remove(&self, dir: &Directory) -> Result<()> {
        delete(&self.conn, dir)
    }

    /// Removes all the given directories. If any removal fails, everything is rolled back.
    pub fn remove_range(&mut self, dirs: &[Directory]) -> Result<()> {
        let tx = self.conn.transaction()?;
        for dir in dirs {
            delete(&tx, dir)?;
        }

        tx.commit()
    }
}

fn from_row(row: &Row) -> Result<Directory> {
    Ok(Directory {
        id: row.get("id")?,
        path: path_from_bytes(row.get_ref("path")?.as_bytes()?),
    })
}

fn delete(conn: &Connection, dir: &Directory) -> Result<()> {
    conn.execute("DELETE FROM directories WHERE id = ?1", [dir.id])?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database;

    // Dropping the returned TempDir deletes the database as well
    fn repository(paths: &[&str]) -> (tempfile::TempDir, DirectoryRepository) {
        let tmp = tempfile::tempdir().unwrap();
        let db_path = tmp.path().join("data.db");
        database::initialize(&db_path).unwrap();

        let repo = DirectoryRepository::new(database::open(&db_path).unwrap());
        for p in paths {
            repo.add(Path::new(p)).unwrap();
        }
        (tmp, repo)
    }

    fn paths(repo: &DirectoryRepository) -> Vec<String> {
        let dirs = repo.find_all().unwrap();
        dirs.iter().map(|d| d.path.display().to_string()).collect()
    }

    #[test]
    fn find_all_sorts_by_path_length() {
        let (_tmp, repo) = repository(&["/long/path", "/b", "/a"]);
        assert_eq!(paths(&repo), ["/b", "/a", "/long/path"]);
    }

    #[test]
    fn find_by_path() {
        let (_tmp, repo) = repository(&["/a"]);
        let found = repo.find_by_path(Path::new("/a")).unwrap();
        assert_eq!(found.unwrap().path, Path::new("/a"));
        assert_eq!(repo.find_by_path(Path::new("/b")).unwrap(), None);
    }

    #[test]
    fn remove() {
        let (_tmp, mut repo) = repository(&["/a", "/b", "/c"]);
        let dirs = repo.find_all().unwrap();
        repo.remove(&dirs[0]).unwrap();
        repo.remove_range(&dirs[1..2]).unwrap();
        assert_eq!(paths(&repo), ["/c"]);
    }

    // A single failure also rolls back the preceding removals
    #[test]
    fn remove_range_rolls_back() {
        let (_tmp, mut repo) = repository(&["/a", "/b"]);
        repo.conn
            .execute_batch(
                "CREATE TRIGGER t BEFORE DELETE ON directories WHEN old.path = '/b'
                 BEGIN SELECT RAISE(ABORT, 'refused'); END",
            )
            .unwrap();

        let dirs = repo.find_all().unwrap();
        assert!(repo.remove_range(&dirs).is_err());
        assert_eq!(paths(&repo), ["/a", "/b"]);
    }

    // Database errors are neither swallowed nor confused with "not found"
    #[test]
    fn database_errors_are_returned() {
        let (_tmp, mut repo) = repository(&["/a"]);
        let dirs = repo.find_all().unwrap();
        repo.conn.execute("DROP TABLE directories", []).unwrap();

        assert!(repo.find_all().is_err());
        assert!(repo.find_by_path(Path::new("/a")).is_err());
        assert!(repo.add(Path::new("/b")).is_err());
        assert!(repo.remove(&dirs[0]).is_err());
        assert!(repo.remove_range(&dirs).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn keeps_non_utf8_path() {
        let (_tmp, repo) = repository(&[]);
        let path = path_from_bytes(b"/a\xff");
        repo.add(&path).unwrap();
        assert_eq!(repo.find_all().unwrap()[0].path, path);
        assert!(repo.find_by_path(&path).unwrap().is_some());
    }
}
