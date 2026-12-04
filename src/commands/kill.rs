//! The `kill` and `kill-all` subcommands.

use crate::{config, utils::tmux};
use anyhow::{Context, Result};
use log::info;

/// Switches the client to the default session and kills the session this was called from. The
/// default session itself is never killed; tmux shows a message instead.
///
/// # Errors
///
/// Returns an error outside of tmux or if a tmux command fails.
pub(crate) fn kill_current_session() -> Result<()> {
    let default_session = config::default_session();
    // Must run before switching: afterwards the client is in the default session.
    let current_session = tmux::current_session().context("Error getting current session")?;
    info!("Current session: '{current_session}'");

    info!("Switching to the default session '{default_session}'");
    tmux::tmux_switch_client(&default_session).context("Error switching to default session")?;

    if current_session == default_session {
        info!("Not killing the default session");
        tmux::tmux_display_message(&format!(
            "Can't kill the default session: '{default_session}'"
        ))
        .context("Error sending 'Can't kill the default session' notification")?;
    } else {
        info!("Killing '{current_session}'");
        tmux::tmux_kill_session(&current_session).context("Error killing current session")?;
    }

    Ok(())
}

/// Switches the client to the default session and kills every other session.
///
/// # Errors
///
/// Returns an error if a tmux command fails, e.g. outside of tmux.
pub(crate) fn kill_all_sessions() -> Result<()> {
    let default_session = config::default_session();

    info!("Switching to the default session '{default_session}' and killing all other sessions");
    tmux::tmux_switch_client(&default_session).context("Error switching to default session")?;
    tmux::tmux_kill_other_sessions(&default_session).context("Error killing all other sessions")?;

    Ok(())
}
