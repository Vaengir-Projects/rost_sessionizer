//! The `frecency` subcommand: list and edit the entries of the frecency database.

use crate::{
    db,
    utils::types::{dir::Dir, session_name::SessionName},
};
use anyhow::{Context, Result};
use clap::ArgMatches;
use log::info;
use std::path::{Path, PathBuf};

/// Runs the `frecency` subcommand in `sub_matches`: `list`, `new`, `add`, `modify` or `remove`.
///
/// # Errors
///
/// Returns an error if the database can't be opened or changed, e.g. when an entry doesn't exist, a
/// name is already taken or a path isn't a readable directory.
pub(crate) fn frecency(sub_matches: &ArgMatches) -> Result<()> {
    match sub_matches.subcommand() {
        Some(("new", sm)) => new(sm),
        Some(("add", sm)) => add(sm),
        Some(("remove", sm)) => remove(sm),
        Some(("modify", sm)) => modify(sm),
        Some(("list", _)) => list(),
        e => unreachable!("Should be unreachable!: {:?}", e),
    }
}

fn new(sub_matches: &ArgMatches) -> Result<()> {
    let name = sub_matches
        .get_one::<SessionName>("name")
        .context("Error getting the name value from the input")?;
    let path = sub_matches
        .get_one::<PathBuf>("path")
        .context("Error getting the path value from the input")?;
    let dir = Dir::try_from((name.clone(), path.as_path()))?;

    let conn = db::open().context("Error getting database connection")?;

    info!("Adding '{}' at {}", dir.name, dir.path.display());
    db::new(&conn, &dir)
        .with_context(|| format!("Error adding dir: '{dir:#?}' to frecency database"))
}

fn add(sub_matches: &ArgMatches) -> Result<()> {
    let path = std::env::current_dir()
        .context("Error getting current directory")?
        .canonicalize()
        .context("Error canonicalizing the given path")?;
    let name = if let Some(name) = sub_matches.get_one::<SessionName>("name") {
        name.clone()
    } else {
        let path_file_name = path
            .file_name()
            .context("The current directory has no name (is it '/'?), please pass one")?
            .to_string_lossy();
        if sub_matches.get_flag("worktree") {
            let parent_name = path
                .parent()
                .and_then(Path::file_name)
                .context("The current directory has no parent")?
                .to_string_lossy();
            SessionName::new(&format!("{parent_name}/{path_file_name}"))
        } else {
            SessionName::new(&path_file_name)
        }
    };

    let dir = Dir::from((name, path, None));
    let conn = db::open().context("Error getting database connection")?;

    info!("Adding '{}' at {}", dir.name, dir.path.display());
    db::new(&conn, &dir)
        .with_context(|| format!("Error adding dir: '{dir:#?}' to frecency database"))
}

fn modify(sub_matches: &ArgMatches) -> Result<()> {
    let old_name = sub_matches
        .get_one::<SessionName>("old_name")
        .context("Error getting the old_name value from the input")?;
    let new_name = sub_matches
        .get_one::<SessionName>("new_name")
        .context("Error getting the new_name value from the input")?;

    let conn = db::open().context("Error getting database connection")?;

    info!("Renaming '{old_name}' to '{new_name}'");
    db::modify(&conn, old_name, new_name)
        .with_context(|| format!("Error updating entry: '{old_name}' with '{new_name}'"))
}

fn remove(sub_matches: &ArgMatches) -> Result<()> {
    let name = sub_matches
        .get_one::<SessionName>("name")
        .context("Error getting the name value from the input")?;

    let conn = db::open().context("Error getting database connection")?;

    info!("Removing '{name}'");
    db::remove(&conn, name)
        .with_context(|| format!("Error removing entry: '{name}' from frecency database"))
}

fn list() -> Result<()> {
    let conn = db::open().context("Error getting database connection")?;

    db::select_all(&conn).context("Error printing frecency database entries")?;

    Ok(())
}
