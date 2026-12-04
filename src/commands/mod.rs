//! The clap definition and the subcommands of the CLI.
//!
//! [`cli`] defines the command line, the other modules implement the subcommands. `config
//! example` only prints [`crate::config::EXAMPLE_CONFIG_FILE`] and is handled in [`mod@crate::run`].

pub(crate) mod cli;

pub(crate) mod frecency;

pub(crate) mod kill;

pub(crate) mod open;

pub(crate) mod startup;
