//! The `startup` subcommand.

use crate::{
    config,
    utils::{tmux, types::session_name::SessionName},
};
use anyhow::{Context, Result};
use log::info;
use std::env;

/// Creates the default session with two shell windows in the home directory if it isn't running,
/// then attaches to it outside of tmux or switches to it inside tmux. Inside tmux, an already
/// running default session only gets a message.
///
/// # Errors
///
/// Returns an error if `$HOME` isn't set or a tmux command fails.
pub(crate) fn startup() -> Result<()> {
    let default_session = config::default_session();
    if tmux::inside_tmux() {
        let default_session_exists =
            tmux::tmux_session_exists(&default_session).with_context(|| {
                format!("Error checking if default session '{default_session}' exists")
            })?;
        if default_session_exists {
            info!("Default session '{default_session}' is already running");
            tmux::tmux_display_message(&format!(
                "The default session '{default_session}' is already running"
            ))
            .context("Error sending 'Default session already running' notification")?;
        } else {
            info!("Creating default session '{default_session}' and switching to it");
            create_default_session(&default_session)
                .with_context(|| format!("Error creating default session '{default_session}'"))?;
            tmux::tmux_switch_client(&default_session).with_context(|| {
                format!("Error switching to first window of default session '{default_session}'")
            })?;
        }
    } else {
        info!("Creating default session '{default_session}' and attaching to it");
        create_default_session(&default_session)
            .with_context(|| format!("Error creating default session '{default_session}'"))?;
        tmux::tmux_command_without_output(&[
            "attach-session",
            "-t",
            &format!("{}:^", default_session.target()),
        ])
        .with_context(|| format!("Error attaching to default session '{default_session}'"))?;
    }

    Ok(())
}

fn create_default_session(default_session: &SessionName) -> Result<()> {
    let default_session_exists = tmux::tmux_session_exists(default_session)
        .with_context(|| format!("Error checking if default session '{default_session}' exists"))?;
    if default_session_exists {
        return Ok(());
    }

    let home = env::var("HOME").context("Error getting $HOME")?;
    tmux::tmux_command_without_output(&[
        "new-session",
        "-ds",
        default_session.as_str(),
        "-c",
        &home,
    ])
    .with_context(|| format!("Error creating default tmux session '{default_session}'"))?;
    tmux::tmux_command_without_output(&[
        "new-window",
        "-t",
        &format!("{}:", default_session.target()),
        "-c",
        &home,
    ])
    .with_context(|| {
        format!("Error creating second window for default session '{default_session}'")
    })?;

    Ok(())
}
