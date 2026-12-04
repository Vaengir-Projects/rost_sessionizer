//! The library behind the `rost_sessionizer` command line tool.
//!
//! `rost_sessionizer` is a tmux sessionizer: it finds directories, git repositories and worktrees
//! below the configured paths, lets you pick one with fzf and switches to its tmux session,
//! creating the session with the configured layout first if needed. The crate is used through its
//! binary; installation and usage are described in the
//! [README](https://github.com/Vaengir-Projects/rost_sessionizer#readme).
//!
//! The binary only calls [`run()`], everything else is internal.

pub(crate) mod commands;

pub(crate) mod config;

pub(crate) mod db;

pub(crate) mod run;

pub(crate) mod utils;

pub use run::run;
