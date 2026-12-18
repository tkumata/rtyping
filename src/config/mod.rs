mod file_write;
mod history_storage;
mod paths;
mod storage;

#[cfg(test)]
mod tests;

use std::io;

use crate::domain::config::{AppConfig, ConfigLoadReport};
use crate::domain::history::{HistoryEntry, HistoryLoadReport};

pub fn load_config() -> io::Result<ConfigLoadReport> {
    load_config_with_paths(&paths::config_paths()?, paths::alternate_config_paths)
}

fn load_config_with_paths(
    paths: &paths::ConfigPaths,
    resolve_alternate: impl FnOnce() -> io::Result<Option<paths::ConfigPaths>>,
) -> io::Result<ConfigLoadReport> {
    if !paths.config_path.try_exists()?
        && let Some(alternate) = resolve_alternate()?
    {
        return storage::load_config_from_path(&alternate.config_path);
    }
    storage::load_config_from_path(&paths.config_path)
}

pub fn save_config(config: &AppConfig) -> io::Result<()> {
    let paths = paths::config_paths()?;
    storage::save_config_to_path(config, &paths.config_path)
}

pub fn load_history() -> io::Result<HistoryLoadReport> {
    let history_path = paths::history_path()?;
    history_storage::load_history_from_path(&history_path)
}

pub fn append_history(entry: HistoryEntry) -> io::Result<Vec<HistoryEntry>> {
    let history_path = paths::history_path()?;
    history_storage::append_history_to_path(entry, &history_path)
}

pub fn reset_history() -> io::Result<()> {
    history_storage::reset_history_at_path(&paths::history_path()?)
}
