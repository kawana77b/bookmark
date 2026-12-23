pub mod add;
pub mod completion;
pub mod get;
pub mod init;
pub mod refresh;
pub mod remove;
pub mod status;

use crate::model::Directory;
use crate::repository::DirectoryRepository;
use crate::{Result, config, database, picker};

/// Connects to the initialized database and returns a repository.
fn open_repository() -> Result<DirectoryRepository> {
    let db_path = config::db_path()?;
    if !db_path.is_file() {
        return Err(format!(
            "database file does not exist. run '{} init <shell>' first",
            config::APP_NAME
        )
        .into());
    }

    Ok(DirectoryRepository::new(database::open(&db_path)?))
}

/// Lets the user choose one of all bookmarked directories. Returns `None` if nothing was selected.
fn choose_directory(repo: &DirectoryRepository) -> Result<Option<Directory>> {
    let dirs = repo.find_all()?;
    if dirs.is_empty() {
        return Err("bookmark is empty".into());
    }

    let paths: Vec<_> = dirs.iter().map(|d| d.path.display().to_string()).collect();
    let index = picker::select(&paths, &config::load().picker)?;

    Ok(index.map(|i| dirs[i].clone()))
}
