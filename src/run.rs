//! Parsing the command line and running the chosen command.

use crate::{
    commands::{
        cli::{SearchMode, build_cli, completion_hint, print_completions},
        frecency, kill, open, startup,
    },
    config,
};
use anyhow::{Context, Result};
use clap_complete::Shell;

/// Parses the command line and runs the chosen command.
///
/// # Errors
///
/// Returns an error if the configuration can't be loaded or the chosen command fails.
pub fn run() -> Result<()> {
    let args = build_cli().get_matches();

    env_logger::Builder::new()
        .filter_level(match args.get_count("verbose") {
            0 => log::LevelFilter::Warn,
            1 => log::LevelFilter::Info,
            _ => log::LevelFilter::Debug,
        })
        .format_timestamp(None)
        .parse_default_env()
        .init();

    if let Some(("config", sub_matches)) = args.subcommand() {
        match sub_matches.subcommand_name() {
            Some("example") => print!("{}", config::EXAMPLE_CONFIG_FILE),
            Some("validate") => {
                if !config::validate::validate().context("Error validating the configuration")? {
                    std::process::exit(1);
                }
            }
            name => unreachable!("Unknown config subcommand: {name:?}"),
        }

        return Ok(());
    }

    if let Some(generator) = args.get_one::<Shell>("generator").copied() {
        let mut cmd = build_cli();
        print_completions(generator, &mut cmd);
        eprintln!("Generated {generator} completion script");
        eprintln!("{}", completion_hint(generator));

        return Ok(());
    }

    config::init().context("Error loading the configuration")?;

    match args.subcommand() {
        Some(("open", sub_matches)) => {
            let search_mode = sub_matches
                .get_many::<SearchMode>("search")
                .context("No search mode given")?;
            open::open(search_mode).context("Error while running the open command")?;
        }
        Some(("kill", _sub_matches)) => {
            kill::kill_current_session().context("Error while trying to kill current session")?;
        }
        Some(("kill-all", _sub_matches)) => {
            kill::kill_all_sessions().context("Error while trying to kill all sessions")?;
        }
        Some(("startup", _sub_matches)) => {
            startup::startup().context("Error while starting default tmux session")?;
        }
        Some(("frecency", sub_matches)) => {
            frecency::frecency(sub_matches)
                .context("Error while managing the frecency database")?;
        }
        None => build_cli().print_help()?,
        e => unreachable!("Should be unreachable!: {:?}", e),
    }

    Ok(())
}
