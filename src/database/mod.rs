use std::fs;
use std::path::Path;

use rusqlite::Connection;

use crate::Result;

/// Connects to the database.
pub fn open(db_path: &Path) -> rusqlite::Result<Connection> {
    Connection::open(db_path)
}

/// Initializes the database. Does nothing if it is already initialized.
pub fn initialize(db_path: &Path) -> Result<()> {
    if let Some(dir) = db_path.parent() {
        fs::create_dir_all(dir)
            .map_err(|e| format!("failed to create the database directory: {e}"))?;
    }

    let conn = open(db_path).map_err(|e| format!("failed to open the database: {e}"))?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS directories (
            id integer PRIMARY KEY AUTOINCREMENT,
            path text,
            created_at datetime
        )",
        [],
    )
    .map_err(|e| format!("failed to create the database tables: {e}"))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(db_path: &Path) -> i64 {
        open(db_path)
            .unwrap()
            .query_row("SELECT count(*) FROM directories", [], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn initialize_keeps_existing_data() {
        let tmp = tempfile::tempdir().unwrap();
        let db_path = tmp.path().join("sub").join("data.db");
        initialize(&db_path).unwrap();
        open(&db_path)
            .unwrap()
            .execute("INSERT INTO directories (path) VALUES ('/a')", [])
            .unwrap();

        initialize(&db_path).unwrap();
        assert_eq!(count(&db_path), 1);
    }

    // Recovers when a previous initialization failed halfway and left only an empty file
    #[test]
    fn initialize_recovers_empty_file() {
        let tmp = tempfile::tempdir().unwrap();
        let db_path = tmp.path().join("data.db");
        fs::write(&db_path, "").unwrap();

        initialize(&db_path).unwrap();
        assert_eq!(count(&db_path), 0);
    }

    #[test]
    fn initialize_reports_failure() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("file");
        fs::write(&file, "").unwrap();

        assert!(initialize(&file.join("data.db")).is_err());
    }
}
