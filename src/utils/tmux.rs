//! Wrappers around the tmux commands the crate needs.

use crate::{
    config,
    utils::types::{dir::Dir, session_name::SessionName},
};
use anyhow::{Context, Result, bail};
use log::{debug, info};
use std::{
    env,
    path::PathBuf,
    process::{Command, Stdio},
};

/// Runs tmux with `args` on the current terminal, which `attach-session` needs, and fails on a
/// non-zero exit status.
pub(crate) fn tmux_command_without_output(args: &[&str]) -> Result<()> {
    let mut command = Command::new("tmux");
    command.args(args);
    debug!("Running {command:?}");
    let status = command
        .status()
        .with_context(|| format!("Error running {command:?}"))?;

    if !status.success() {
        bail!("{command:?} failed with {status}");
    }

    Ok(())
}

/// Runs tmux with `args` and returns its stdout. On a non-zero exit status, the error contains
/// tmux's stderr.
pub(crate) fn tmux_command_with_output(args: &[&str]) -> Result<String> {
    let mut command = Command::new("tmux");
    command.args(args);
    debug!("Running {command:?}");
    let output = command
        .output()
        .with_context(|| format!("Error running {command:?}"))?;

    if !output.status.success() {
        bail!(
            "{command:?} failed with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Switches the client to the first window of `target_session` inside tmux, or attaches to it
/// outside of tmux, which blocks until you detach.
pub(crate) fn switch_or_attach(target_session: &SessionName) -> Result<()> {
    if inside_tmux() {
        info!("Switching to '{target_session}'");
        tmux_switch_client(target_session)
    } else {
        info!("Attaching to '{target_session}'");
        tmux_command_without_output(&[
            "attach-session",
            "-t",
            &format!("{}:^", target_session.target()),
        ])
        .with_context(|| format!("Error attaching to session '{target_session}'"))
    }
}

/// Switches the client to the first window of `target_session`.
pub(crate) fn tmux_switch_client(target_session: &SessionName) -> Result<()> {
    tmux_command_without_output(&[
        "switch-client",
        "-t",
        &format!("{}:^", target_session.target()),
    ])
    .with_context(|| format!("Error switching tmux client to '{target_session}'"))?;

    Ok(())
}

pub(crate) fn tmux_kill_session(target_session: &SessionName) -> Result<()> {
    tmux_command_without_output(&["kill-session", "-t", &target_session.target()])
        .with_context(|| format!("Error killing session '{target_session}'"))?;

    Ok(())
}

pub(crate) fn tmux_kill_other_sessions(keep: &SessionName) -> Result<()> {
    tmux_command_without_output(&["kill-session", "-a", "-t", &keep.target()])
        .with_context(|| format!("Error killing all sessions except '{keep}'"))
}

pub(crate) fn tmux_display_message(message: &str) -> Result<()> {
    tmux_command_without_output(&["display-message", message]).context("Error sending notification")
}

pub(crate) fn tmux_session_exists(target_session: &SessionName) -> Result<bool> {
    debug!("Running tmux has-session -t {}", target_session.target());
    Command::new("tmux")
        .args(["has-session", "-t", &target_session.target()])
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .context("Error checking if session exists")
}

pub(crate) fn inside_tmux() -> bool {
    env::var_os("TMUX").is_some_and(|value| !value.is_empty())
}

/// The session this process runs in. Fails outside of tmux.
pub(crate) fn current_session() -> Result<SessionName> {
    // Outside tmux, `display-message` falls back to the most recently used session instead of
    // failing, which would make `kill` target a session it wasn't called from.
    if !inside_tmux() {
        bail!("Not running inside tmux, so there is no current session");
    }

    let output = tmux_command_with_output(&["display-message", "-p", "#{session_name}"])
        .context("Error asking tmux for the current session")?;

    parse_session_name(&output)
}

fn parse_session_name(output: &str) -> Result<SessionName> {
    let name = output.trim();
    if name.is_empty() {
        bail!("tmux didn't report a current session");
    }

    Ok(SessionName::new(name))
}

/// All running sessions. Outside of tmux, a failing `list-sessions`, usually because no server runs
/// yet, means none.
pub(crate) fn existing_sessions() -> Result<Vec<Dir>> {
    let output =
        match tmux_command_with_output(&["list-sessions", "-F", "#{session_name}:#{session_path}"])
        {
            Ok(output) => output,
            Err(error) if !inside_tmux() => {
                debug!("No tmux server running: {error:#}");
                return Ok(Vec::new());
            }
            Err(error) => return Err(error).context("Error listing existing tmux sessions"),
        };

    parse_sessions(&output)
}

/// Parses the output of `list-sessions -F '#{session_name}:#{session_path}'`. Only the first `:`
/// separates, because a session name can't contain one but a path can.
fn parse_sessions(output: &str) -> Result<Vec<Dir>> {
    output
        .lines()
        .map(|line| {
            let (name, path) = line
                .split_once(':')
                .with_context(|| format!("Unexpected line from tmux list-sessions: '{line}'"))?;
            Ok(Dir::session(SessionName::new(name), PathBuf::from(path)))
        })
        .collect()
}

/// Creates the session for `selected_session` with the configured windows and panes, without
/// switching to it.
pub(crate) fn create_tmux_session(selected_session: &Dir) -> Result<()> {
    let path_str = selected_session.path.to_string_lossy();
    let size = if inside_tmux() {
        let (cols, rows) = client_terminal_size().context("Error getting client terminal size")?;
        Some((cols.to_string(), rows.to_string()))
    } else {
        None
    };
    let next_window = format!("{}:", selected_session.name.target());

    for (index, window) in config::windows().iter().enumerate() {
        let Some((first, rest)) = window.panes.split_first() else {
            continue;
        };

        let mut args = if index == 0 {
            let mut args = vec!["new-session", "-d", "-s", selected_session.name.as_str()];
            if let Some((cols, rows)) = &size {
                args.extend(["-x", cols, "-y", rows]);
            }
            args
        } else {
            vec!["new-window", "-t", &next_window]
        };
        args.extend(["-c", &path_str, "-P", "-F", "#{pane_id}"]);
        if let Some(name) = &window.name {
            args.extend(["-n", name]);
        }
        let first_command = pane_command(first);
        if let Some(command) = &first_command {
            args.push(command);
        }
        let first_pane = tmux_command_with_output(&args)
            .context("Error creating window")?
            .trim()
            .to_owned();
        for pane in rest {
            let mut split = vec!["split-window", "-t", &first_pane, "-c", &path_str];
            let command = pane_command(pane);
            if let Some(command) = &command {
                split.push(command);
            }
            tmux_command_without_output(&split).context("Error splitting window")?;
        }
        if let Some(layout) = window.layout {
            tmux_command_without_output(&["select-layout", "-t", &first_pane, layout.as_tmux()])
                .context("Error applying layout")?;
        }
        tmux_command_without_output(&["select-pane", "-t", &first_pane])
            .context("Error selecting the first pane")?;
    }

    Ok(())
}

/// `None` for an empty pane, which tmux starts as a plain shell, otherwise the command followed by
/// a shell.
fn pane_command(pane: &str) -> Option<String> {
    (!pane.trim().is_empty()).then(|| format!("{pane}; exec $SHELL"))
}

fn client_terminal_size() -> Result<(u16, u16)> {
    let output =
        tmux_command_with_output(&["display-message", "-p", "#{client_width}x#{client_height}"])
            .context("Error asking tmux for the client size")?;

    parse_terminal_size(&output)
}

fn parse_terminal_size(output: &str) -> Result<(u16, u16)> {
    let (w, h) = output
        .trim()
        .split_once('x')
        .context("Unexpected format from tmux display-message")?;

    Ok((
        w.parse().context("Error parsing cols")?,
        h.parse().context("Error parsing rows")?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::fmt::Write;
    use test_strategy::proptest;

    mod parse_session_name {
        use super::*;

        #[test]
        fn rejects_empty_output() {
            for output in ["", "\n", "  \n"] {
                assert!(parse_session_name(output).is_err(), "{output:?}");
            }
        }

        #[proptest]
        fn round_trip(#[strategy("[^:.\\s]([^:.\n\r]{0,18}[^:.\\s])?")] name: String) {
            let output = format!("{name}\n");
            let parsed = parse_session_name(&output).unwrap();
            prop_assert_eq!(parsed.as_str(), name.as_str());
        }
    }

    mod parse_sessions {
        use super::*;

        #[test]
        fn empty_output_no_sessions() {
            assert_eq!(parse_sessions("").unwrap(), []);
        }

        #[test]
        fn first_colon_separates_name_and_path() {
            let sessions = parse_sessions("repo:/home/user/a:b\n").unwrap();
            assert_eq!(sessions[0].name.as_str(), "repo");
            assert_eq!(sessions[0].path, PathBuf::from("/home/user/a:b"));
        }

        #[test]
        fn rejects_lines_without_colon() {
            let error = parse_sessions("repo\n").unwrap_err();
            assert!(error.to_string().contains("'repo'"));
        }

        #[proptest]
        fn round_trip(
            #[strategy(prop::collection::vec(("[^:.\n\r]{1,20}", "/[^\n\r]{0,30}"), 0..10))]
            sessions: Vec<(String, String)>,
        ) {
            let mut output = String::new();
            for (name, path) in &sessions {
                writeln!(output, "{name}:{path}").unwrap();
            }
            let parsed = parse_sessions(&output).unwrap();
            prop_assert_eq!(parsed.len(), sessions.len());
            for (dir, (name, path)) in parsed.iter().zip(&sessions) {
                prop_assert_eq!(dir.name.as_str(), name.as_str());
                prop_assert_eq!(&dir.path, &PathBuf::from(path));
                prop_assert!(dir.has_session);
            }
        }
    }

    mod pane_command {
        use super::*;

        #[test]
        fn empty_pane_is_just_shell() {
            assert_eq!(pane_command(""), None);
        }

        #[test]
        fn only_whitespace_is_just_shell() {
            assert_eq!(pane_command(" "), None);
            assert_eq!(pane_command("\n"), None);
            assert_eq!(pane_command("\t"), None);
        }

        #[test]
        fn command_falls_back_to_shell() {
            assert_eq!(pane_command("nvim"), Some("nvim; exec $SHELL".to_owned()));
        }
    }

    mod parse_terminal_size {
        use super::*;

        #[test]
        fn rejects_malformed_output() {
            for output in [
                "", "x", "80", "80x", "x24", "-1x24", "70000x24", "80x24x1", "abcxdef",
            ] {
                assert!(parse_terminal_size(output).is_err(), "{output:?}");
            }
        }

        #[proptest]
        fn round_trip(#[any] width: u16, #[any] height: u16) {
            let output = format!("{width}x{height}\n");
            prop_assert_eq!(parse_terminal_size(&output).unwrap(), (width, height));
        }

        #[proptest]
        fn never_panics(#[any] output: String) {
            let _ = parse_terminal_size(&output);
        }
    }
}
