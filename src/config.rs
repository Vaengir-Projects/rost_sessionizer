//! Reading the config file and the environment variables.
//!
//! Settings come from `config.toml` in the config directory and from environment variables, which
//! take precedence. [`init`] reads both once; the rest of the crate gets the result through
//! getters.

use crate::utils::types::session_name::SessionName;
use anyhow::{Context, Result, bail};
use log::info;
use serde::Deserialize;
use std::{
    env,
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    sync::{LazyLock, OnceLock},
};

const DEFAULT_SESSION: &str = "Default";
const DEFAULT_DEPTH: usize = 1;

/// An example `config.toml` with every setting commented out, printed by `rost_sessionizer config
/// example`.
pub const EXAMPLE_CONFIG_FILE: &str = r##"# rost_sessionizer configuration
# Remove the leading "# " of a setting to use it.
# DEFAULT_SESSION, SESSIONIZER_PATHS and SESSIONIZER_DEPTH take precedence over this file.

# Session that `startup` creates and `kill` switches to
# default_session = "Default"

# Directories to search, "~" stands for your home directory
# paths = ["~/code", "~/work"]

# How many directory levels below each path get searched, the search stops at repos
# depth = 1

# Windows of new sessions, without them a new session gets a single shell. Each pane runs its
# command and falls back to a shell when it exits, "" starts just a shell. Optional layout per
# window: even-horizontal, even-vertical, main-horizontal, main-vertical or tiled.
# [[windows]]
# name = "Neovim"
# panes = ["nvim"]
#
# [[windows]]
# name = "Bash"
"##;

static CONFIG: OnceLock<Config> = OnceLock::new();
static DEFAULT: LazyLock<Config> = LazyLock::new(Config::default);

#[derive(Debug)]
struct Config {
    default_session: SessionName,
    paths: Vec<PathBuf>,
    depth: usize,
    windows: Vec<Window>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_session: SessionName::new(DEFAULT_SESSION),
            paths: Vec::new(),
            depth: DEFAULT_DEPTH,
            windows: default_windows(),
        }
    }
}

#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    default_session: Option<String>,
    paths: Option<Vec<PathBuf>>,
    depth: Option<usize>,
    windows: Option<Vec<Window>>,
}

#[derive(Debug, Default)]
struct Env {
    default_session: Option<OsString>,
    paths: Option<OsString>,
    depth: Option<OsString>,
}

impl Env {
    /// Reads the environment variables. An empty variable counts as unset.
    fn read() -> Self {
        let var = |key: &str| env::var_os(key).filter(|value| !value.is_empty());
        Self {
            default_session: var("DEFAULT_SESSION"),
            paths: var("SESSIONIZER_PATHS"),
            depth: var("SESSIONIZER_DEPTH"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Layout {
    EvenHorizontal,
    EvenVertical,
    MainHorizontal,
    MainVertical,
    Tiled,
}

impl Layout {
    pub(crate) fn as_tmux(self) -> &'static str {
        match self {
            Self::EvenHorizontal => "even-horizontal",
            Self::EvenVertical => "even-vertical",
            Self::MainHorizontal => "main-horizontal",
            Self::MainVertical => "main-vertical",
            Self::Tiled => "tiled",
        }
    }
}

/// One window of a new session. A pane with an empty command is just a shell.
#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Window {
    pub(crate) name: Option<String>,
    pub(crate) layout: Option<Layout>,
    #[serde(default = "one_shell")]
    pub(crate) panes: Vec<String>,
}

fn one_shell() -> Vec<String> {
    vec![String::new()]
}

fn default_windows() -> Vec<Window> {
    vec![Window {
        name: None,
        layout: None,
        panes: one_shell(),
    }]
}

/// Reads the config file and the environment variables. Later calls keep the first result.
///
/// # Errors
///
/// Returns an error if the config file can't be read or parsed, if `windows` has no window or
/// a window without panes, or if `SESSIONIZER_DEPTH` isn't a number.
pub fn init() -> Result<()> {
    let home = dirs::home_dir().context("Couldn't determine the home directory")?;
    let path = file_path()?;
    let file = match fs::read_to_string(&path) {
        Ok(text) => {
            info!("Reading config file {}", path.display());
            parse(&text).with_context(|| format!("Error parsing {}", path.display()))?
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            info!("No config file at {}", path.display());
            File::default()
        }
        Err(error) => {
            return Err(error).with_context(|| format!("Error reading {}", path.display()));
        }
    };
    let config = resolve(file, Env::read(), &home)?;
    info!(
        "Default session: {}, paths: {:?}, depth: {}, windows: {}",
        config.default_session,
        config.paths,
        config.depth,
        config.windows.len()
    );
    let _ = CONFIG.set(config);

    Ok(())
}

pub(crate) fn default_session() -> SessionName {
    get().default_session.clone()
}

pub(crate) fn paths() -> &'static [PathBuf] {
    &get().paths
}

pub(crate) fn depth() -> usize {
    get().depth
}

pub(crate) fn windows() -> &'static [Window] {
    &get().windows
}

/// The configuration read by [`init`], or the defaults if `init` hasn't run, e.g. in tests.
fn get() -> &'static Config {
    CONFIG.get().unwrap_or(&DEFAULT)
}

/// Path of `config.toml` in the platform's config directory: `$XDG_CONFIG_HOME` or `~/.config` on
/// Linux, `~/Library/Application Support` on macOS.
pub(crate) fn file_path() -> Result<PathBuf> {
    Ok(dirs::config_dir()
        .context("Couldn't determine the config directory")?
        .join("rost_sessionizer")
        .join("config.toml"))
}

fn parse(text: &str) -> Result<File> {
    Ok(toml::from_str(text)?)
}

/// Merges `env` over `file` over the defaults and expands `~` in the paths.
fn resolve(file: File, env: Env, home: &Path) -> Result<Config> {
    let default_session = env
        .default_session
        .map(|name| name.to_string_lossy().into_owned())
        .or(file.default_session)
        .unwrap_or_else(|| DEFAULT_SESSION.to_owned());
    let paths = env
        .paths
        .map(|paths| env::split_paths(&paths).collect())
        .or(file.paths)
        .unwrap_or_default();
    let depth = match env.depth {
        Some(raw) => {
            let raw = raw.to_string_lossy();
            raw.parse().with_context(|| {
                format!("SESSIONIZER_DEPTH must be a whole number of at least 0, not '{raw}'")
            })?
        }
        None => file.depth.unwrap_or(DEFAULT_DEPTH),
    };
    let windows = file.windows.unwrap_or_else(default_windows);
    if windows.is_empty() {
        bail!("`windows` in the config file needs at least one window");
    }
    if windows.iter().any(|window| window.panes.is_empty()) {
        bail!("every window in the config file needs at least one pane");
    }

    Ok(Config {
        default_session: SessionName::new(&default_session),
        paths: paths
            .into_iter()
            .map(|path| expand_tilde(path, home))
            .collect(),
        depth,
        windows,
    })
}

fn expand_tilde(path: PathBuf, home: &Path) -> PathBuf {
    match path.strip_prefix("~") {
        Ok(rest) => home.join(rest),
        Err(_) => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use test_strategy::proptest;

    const HOME: &str = "/home/u";

    mod parse {
        use super::*;

        #[test]
        fn reads_every_key() {
            let file = parse(
                r#"
                default_session = "home"
                paths = ["~", "/srv/code"]
                depth = 3

                [[windows]]
                panes = ["nvim"]
                "#,
            )
            .unwrap();
            assert_eq!(
                file,
                File {
                    default_session: Some("home".to_owned()),
                    paths: Some(vec!["~".into(), "/srv/code".into()]),
                    depth: Some(3),
                    windows: Some(vec![Window {
                        name: None,
                        layout: None,
                        panes: vec!["nvim".to_owned()],
                    }]),
                }
            );
        }

        #[test]
        fn empty_file_sets_nothing() {
            assert_eq!(parse("").unwrap(), File::default());
        }

        #[test]
        fn rejects_unknown_keys() {
            assert!(parse(r#"path = ["~"]"#).is_err());
        }

        #[test]
        fn rejects_wrong_types() {
            for text in [
                "depth = -1",
                r#"depth = "3""#,
                r#"paths = "~""#,
                "default_session = 1",
            ] {
                assert!(parse(text).is_err(), "{text}");
            }
        }
    }

    mod resolve {
        use super::*;

        #[test]
        fn defaults_without_file_or_env() {
            let config = resolve(File::default(), Env::default(), Path::new(HOME)).unwrap();
            assert_eq!(config.default_session, SessionName::new("Default"));
            assert_eq!(config.paths, [] as [PathBuf; 0]);
            assert_eq!(config.depth, 1);
        }

        #[test]
        fn file_replaces_defaults() {
            let file = File {
                default_session: Some("home".to_owned()),
                paths: Some(vec!["/srv/code".into()]),
                depth: Some(3),
                windows: Some(vec![Window {
                    name: Some("Dev".to_owned()),
                    layout: Some(Layout::Tiled),
                    panes: vec!["nvim".to_owned(), String::new()],
                }]),
            };
            let config = resolve(file, Env::default(), Path::new(HOME)).unwrap();
            assert_eq!(config.default_session, SessionName::new("home"));
            assert_eq!(config.paths, [PathBuf::from("/srv/code")]);
            assert_eq!(config.depth, 3);
            assert_eq!(config.windows.len(), 1);
            assert_eq!(config.windows[0].name.as_deref(), Some("Dev"));
        }

        #[test]
        fn env_replaces_file() {
            let file = File {
                default_session: Some("home".to_owned()),
                paths: Some(vec!["/srv/code".into()]),
                depth: Some(3),
                ..File::default()
            };
            let env = Env {
                default_session: Some("main".into()),
                paths: Some("/a:/b".into()),
                depth: Some("0".into()),
            };
            let config = resolve(file, env, Path::new(HOME)).unwrap();
            assert_eq!(config.default_session, SessionName::new("main"));
            assert_eq!(config.paths, [PathBuf::from("/a"), PathBuf::from("/b")]);
            assert_eq!(config.depth, 0);
        }

        #[test]
        fn keeps_empty_path_entries_for_warnings() {
            let env = Env {
                paths: Some(":/a".into()),
                ..Env::default()
            };
            let config = resolve(File::default(), env, Path::new(HOME)).unwrap();
            assert_eq!(config.paths, [PathBuf::new(), PathBuf::from("/a")]);
        }

        #[test]
        fn expands_tilde_in_file() {
            let file = File {
                paths: Some(vec![
                    "~".into(),
                    "~/code".into(),
                    "~other/code".into(),
                    "/srv/~".into(),
                ]),
                ..File::default()
            };
            let config = resolve(file, Env::default(), Path::new(HOME)).unwrap();
            assert_eq!(
                config.paths,
                [
                    PathBuf::from("/home/u"),
                    PathBuf::from("/home/u/code"),
                    PathBuf::from("~other/code"),
                    PathBuf::from("/srv/~"),
                ]
            );
        }

        #[test]
        fn expands_tilde_in_env() {
            let env = Env {
                paths: Some("~/a:/b".into()),
                ..Env::default()
            };
            let config = resolve(File::default(), env, Path::new(HOME)).unwrap();
            assert_eq!(
                config.paths,
                [PathBuf::from("/home/u/a"), PathBuf::from("/b")]
            );
        }

        #[test]
        fn rejects_invalid_depth() {
            let env = Env {
                depth: Some("deep".into()),
                ..Env::default()
            };
            let error = resolve(File::default(), env, Path::new(HOME)).unwrap_err();
            assert!(format!("{error:#}").contains("SESSIONIZER_DEPTH"));
        }

        #[proptest]
        fn env_wins_over_file_wins_over_default(
            #[any] file_depth: Option<u8>,
            #[any] env_depth: Option<u8>,
        ) {
            let file = File {
                depth: file_depth.map(usize::from),
                ..File::default()
            };
            let env = Env {
                depth: env_depth.map(|depth| depth.to_string().into()),
                ..Env::default()
            };
            let config = resolve(file, env, Path::new(HOME)).unwrap();
            prop_assert_eq!(
                config.depth,
                usize::from(env_depth.or(file_depth).unwrap_or(1))
            );
        }
    }

    mod example {
        use super::*;

        #[test]
        fn sets_nothing() {
            assert_eq!(parse(EXAMPLE_CONFIG_FILE).unwrap(), File::default());
        }

        #[test]
        fn every_setting_is_valid_when_uncommented() {
            let uncommented = EXAMPLE_CONFIG_FILE
                .lines()
                .map(|line| {
                    line.strip_prefix("# ")
                        .filter(|rest| rest.contains(" = ") || rest.starts_with('['))
                        .unwrap_or(line)
                })
                .collect::<Vec<_>>()
                .join("\n");
            let file = parse(&uncommented).unwrap();
            assert!(file.default_session.is_some());
            assert!(file.paths.is_some());
            assert!(file.depth.is_some());
            assert!(file.windows.is_some());
        }
    }

    mod windows {
        use super::*;

        #[test]
        fn reads_name_layout_and_panes() {
            let file = parse(
                r#"
                [[windows]]
                name = "Neovim"
                panes = ["nvim"]

                [[windows]]
                name = "Dev"
                layout = "main-vertical"
                panes = ["", "cargo watch -x test"]
                "#,
            )
            .unwrap();
            assert_eq!(
                file.windows.unwrap(),
                [
                    Window {
                        name: Some("Neovim".to_owned()),
                        layout: None,
                        panes: vec!["nvim".to_owned()],
                    },
                    Window {
                        name: Some("Dev".to_owned()),
                        layout: Some(Layout::MainVertical),
                        panes: vec![String::new(), "cargo watch -x test".to_owned()],
                    },
                ]
            );
        }

        #[test]
        fn panes_default_to_one_shell() {
            let file = parse("[[windows]]\nname = \"Bash\"").unwrap();
            assert_eq!(file.windows.unwrap()[0].panes, [String::new()]);
        }

        #[test]
        fn layout_names_are_tmux_presets() {
            for preset in [
                "even-horizontal",
                "even-vertical",
                "main-horizontal",
                "main-vertical",
                "tiled",
            ] {
                let file = parse(&format!("[[windows]]\nlayout = \"{preset}\"")).unwrap();
                let window = &file.windows.unwrap()[0];
                assert_eq!(window.layout.as_ref().unwrap().as_tmux(), preset);
            }
        }

        #[test]
        fn rejects_unknown_layout() {
            assert!(parse("[[windows]]\nlayout = \"diagonal\"").is_err());
        }

        #[test]
        fn rejects_unknown_window_keys() {
            assert!(parse("[[windows]]\ncommand = \"nvim\"").is_err());
        }

        #[test]
        fn default_is_one_shell() {
            let config = resolve(File::default(), Env::default(), Path::new(HOME)).unwrap();
            assert_eq!(
                config.windows,
                [Window {
                    name: None,
                    layout: None,
                    panes: vec![String::new()],
                }]
            );
        }

        #[test]
        fn rejects_empty_windows_and_panes() {
            for text in ["windows = []", "[[windows]]\npanes = []"] {
                let file = parse(text).unwrap();
                assert!(
                    resolve(file, Env::default(), Path::new(HOME)).is_err(),
                    "{text}"
                );
            }
        }
    }
}
