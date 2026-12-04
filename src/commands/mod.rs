//! The clap definition and the subcommands of the CLI.
//!
//! [`cli`] defines the command line, the other modules implement the subcommands. `config
//! example` only prints [`crate::config::EXAMPLE_CONFIG_FILE`] and is handled in [`crate::run`].

pub mod cli;

pub mod frecency;

pub mod kill;

pub mod open;

pub mod startup;
