//!
//! # Tmux Sessionizer rewritten in Rust.
//!
//! Originally inspired by `ThePrimeagen` and `saccorium`.
//! Rewritten because I wanted some more advanced features,
//! like working with *git worktrees*.

use anyhow::{Context, Result};
use clap_complete::Shell;
use rost_sessionizer::{
    commands::{
        cli::{SearchMode, build_cli, completion_hint, print_completions},
        frecency, kill, open, startup,
    },
    config,
};

fn main() -> Result<()> {
    let args = build_cli().get_matches();

    if let Some(generator) = args.get_one::<Shell>("generator").copied() {
        let mut cmd = build_cli();
        print_completions(generator, &mut cmd);
        eprintln!("Generated {generator} completion script");
        eprintln!("{}", completion_hint(generator));

        return Ok(());
    }

    if let Some(("config", _)) = args.subcommand() {
        print!("{}", config::EXAMPLE_CONFIG_FILE);
        return Ok(());
    }

    config::init().context("Error loading the configuration")?;

    match args.subcommand() {
        Some(("open", sub_matches)) => {
            let _verbose = sub_matches.get_flag("verbose");
            let search_mode = sub_matches
                .get_many::<SearchMode>("search")
                .expect("default ensures there is always a value");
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
        e => unreachable!("Should be unreachable!: {:?}", e),
    }

    Ok(())
}
