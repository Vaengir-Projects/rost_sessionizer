//! The `config validate` subcommand: checks the configuration and the tools it needs.

use crate::{config, utils::types::dir};
use anyhow::{Context, Result};
use std::{
    fs,
    io::{self, IsTerminal},
    process::Command,
};

/// Checks the config file, the environment variables, the configured paths and the required tools,
/// and prints the effective configuration and every problem. Returns `false` if there are errors.
///
/// # Errors
///
/// Returns an error if the home or config directory can't be determined.
pub fn validate() -> Result<bool> {
    let home = dirs::home_dir().context("Couldn't determine the home directory")?;
    let config_path = config::file_path()?;
    let mut warnings = Vec::new();
    let mut errors = Vec::new();

    let file = match fs::read_to_string(&config_path) {
        Ok(text) => config::parse(&text).unwrap_or_else(|error| {
            errors.push(format!("{}: {error:#}", config_path.display()));
            config::File::default()
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => config::File::default(),
        Err(error) => {
            errors.push(format!("{}: {error:#}", config_path.display()));
            config::File::default()
        }
    };

    match config::resolve(file, config::Env::read(), &home) {
        Ok(config) => {
            println!("{config:#?}");
            if config.paths.is_empty() {
                warnings.push("no paths configured".to_owned());
            }
            for entry in &config.paths {
                if let Err(error) = dir::Dir::configured(entry) {
                    warnings.push(format!("{error:#}"));
                }
            }
            for pane in config.windows.iter().flat_map(|window| &window.panes) {
                if let Some(program) = program(pane).filter(|program| !found_in_path(program)) {
                    warnings.push(format!("`{program}` from the layout isn't in PATH"));
                }
            }
        }
        Err(error) => errors.push(format!("{error:#}")),
    }

    if !found_in_path("tmux") {
        errors.push("tmux isn't installed or not in PATH".to_owned());
    }
    if !found_in_path("fzf") {
        errors.push("fzf isn't installed or not in PATH".to_owned());
    }
    if let Ok(output) = Command::new("fzf").arg("--version").output() {
        let output = String::from_utf8_lossy(&output.stdout);
        if fzf_version(&output).is_none_or(|version| version < (0, 63)) {
            warnings.push(format!(
                "fzf {} isn't 0.63 or newer, `open` fails when it has to show warnings",
                output.trim()
            ));
        }
    }

    let (yellow, red, reset) = if io::stdout().is_terminal() {
        ("\x1b[33m", "\x1b[31m", "\x1b[0m")
    } else {
        ("", "", "")
    };
    for warning in warnings {
        println!("{yellow} Warning:{reset} {warning}");
    }
    for error in &errors {
        println!("{red} Error:{reset} {error}");
    }

    Ok(errors.is_empty())
}

fn fzf_version(output: &str) -> Option<(u32, u32)> {
    let mut numbers = output.split_whitespace().next()?.split('.');
    let major = numbers.next()?.parse().ok()?;
    let minor = numbers.next()?.parse().ok()?;

    Some((major, minor))
}

// The program a pane command starts, skipping `VAR=value` in front. `None` for a pane that is just
// a shell.
fn program(command: &str) -> Option<&str> {
    command.split_whitespace().find(|word| !word.contains('='))
}

fn found_in_path(program: &str) -> bool {
    Command::new("sh")
        .args(["-c", "command -v \"$1\" >/dev/null", "sh", program])
        .status()
        .is_ok_and(|status| status.success())
}
