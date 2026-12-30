# rost_sessionizer

[![Test](https://github.com/Vaengir-Projects/rost_sessionizer/actions/workflows/test.yml/badge.svg)](https://github.com/Vaengir-Projects/rost_sessionizer/actions/workflows/test.yml)
[![Codecov](https://codecov.io/github/Vaengir-Projects/rost_sessionizer/coverage.svg?branch=main)](https://app.codecov.io/gh/Vaengir-Projects/rost_sessionizer)
[![dependency status](https://deps.rs/repo/github/Vaengir-Projects/rost_sessionizer/status.svg)](https://deps.rs/repo/github/Vaengir-Projects/rost_sessionizer)
[![Crates.io](https://img.shields.io/crates/v/rost_sessionizer.svg)](https://crates.io/crates/rost_sessionizer)
[![docs.rs](https://docs.rs/rost_sessionizer/badge.svg)](https://docs.rs/rost_sessionizer)

CLI tool which integrates with tmux to manage sessions based on project directories. It is intended to work well with
git worktrees.

- Finds directories, git repositories and worktrees below the configured paths and lets you pick one with fzf.
- Remembers what you open and sorts frequently and recently used entries first.
- Works inside tmux (switches the client) and outside of it (attaches).
- Creates new sessions with a configurable layout of windows and panes.

## Requirements

- tmux
- fzf 0.63 or newer, because warnings are shown in the fzf footer
- Rust 1.89 or newer to build it

## Installation

```sh
cargo install --locked rost_sessionizer
```

Or the latest version from GitHub:

```sh
cargo install --locked --git https://github.com/Vaengir-Projects/rost_sessionizer
```

Or from a clone:

```sh
git clone https://github.com/Vaengir-Projects/rost_sessionizer
cd rost_sessionizer
cargo install --path .
```

### Shell Completions

`rost_sessionizer -G <shell>` prints the completion script for bash, elvish, fish, powershell or zsh to stdout and
tells you on stderr where to put it, for example:

```sh
rost_sessionizer -G bash > ~/.local/share/bash-completion/completions/rost_sessionizer
```

## Usage

### Open

```sh
rost_sessionizer open [-s <mode>...]
```

Lists the running sessions, the frecency entries and the directories, repositories and worktrees below the configured
paths in fzf. Picking an entry switches to its session, or creates the session with the configured layout first. Inside
tmux the client switches to it; outside of tmux `open` attaches to it and starts a tmux server if none is running.

`-s`/`--search` limits what is searched: `all` (default), `frecency`, `worktrees`, `repos` and `dirs`, up to four at
once, e.g. `rost_sessionizer open -s repos worktrees`. If two entries have the same name, frecency entries win over
worktrees, worktrees over repositories and repositories over plain directories.

fzf lists the default session first, then the running sessions in bold, then everything else by frecency and finally
alphabetically. Problems with the configured paths are shown in the fzf footer.

### Kill and Kill-All

```sh
rost_sessionizer kill
rost_sessionizer kill-all
```

`kill` switches to the default session and kills the session it was called from. The default session itself is never
killed. `kill-all` switches to the default session and kills every other session. Both have to run inside tmux.

### Startup

```sh
rost_sessionizer startup
```

Creates the default session (two shell windows in your home directory) if it isn't running yet. Outside of tmux it
attaches to it, inside tmux it switches to it. See [Example Tmux Setup](#example-tmux-setup) for starting it with every
new terminal.

### Frecency

Every session you open gets ranked by how often and how recently you used it. The score is the rank times the factor
for the last visit: 4 within the last hour, 2 within the last day, 0.5 within the last week and 0.25 after that. When
the ranks add up to more than 10,000, all of them shrink, and entries that fade below 1 are removed. Entries whose
directory no longer exists are removed automatically.

```sh
rost_sessionizer frecency list                         # alias: f l
rost_sessionizer frecency new <name> <path>            # alias: f n
rost_sessionizer frecency add [<name>]                 # alias: f a, the current directory
rost_sessionizer frecency add --worktree               # name it <parent>/<directory>
rost_sessionizer frecency modify <old_name> <new_name> # alias: f mod
rost_sessionizer frecency remove <name>                # alias: f rm
```

Entries created with `new` or `add` act as bookmarks: they start without a rank and are never removed by aging.

### Config

```sh
rost_sessionizer config example
rost_sessionizer config validate
```

`example` prints an example config file, see [Configuration](#configuration). `validate` prints the effective
configuration and checks the config file, the environment variables, the configured paths and whether tmux, fzf and the
programs from the layout can be found. It exits with 1 if the configuration can't be used. Warnings, like a missing
path, don't change the exit code.

### Command Line Interface

```help
Usage: rost_sessionizer [OPTIONS] [COMMAND]

Commands:
  open      Open a new or switch to an existing session in tmux
  kill      Kill active session
  kill-all  Kill all active sessions
  startup   Start tmux with the default session
  frecency  Work with the frecency data [alias: f]
  config    Work with the configuration
  help      Print this message or the help of the given subcommand(s)

Options:
  -G, --generate <shell>  Print the completion script for <shell> to stdout [possible values: bash, elvish, fish, powershell, zsh]
  -v, --verbose...        Show each step (-vv also shows every tmux command)
  -h, --help              Print help
  -V, --version           Print version
```

`rost_sessionizer <command> --help` shows the options of each command.

## Configuration

Settings are read from `config.toml` in the config directory:
- Linux: `$XDG_CONFIG_HOME/rost_sessionizer/config.toml`, otherwise `~/.config/rost_sessionizer/config.toml`
- macOS: `~/Library/Application Support/rost_sessionizer/config.toml`

`rost_sessionizer config example` prints an example to start from, `rost_sessionizer config validate` checks it.

| Setting           | Environment variable              | Default   | Meaning                                                   |
| ----------------- | --------------------------------- | --------- | --------------------------------------------------------- |
| `default_session` | `DEFAULT_SESSION`                 | `Default` | Session that `startup` creates and `kill` switches to     |
| `paths`           | `SESSIONIZER_PATHS`, split by `:` | none      | Directories to search, `~` stands for the home directory  |
| `depth`           | `SESSIONIZER_DEPTH`               | `1`       | Directory levels searched below each path                 |
| `windows`         | -                                 | one shell | Windows and panes of new sessions, see below              |

Environment variables take precedence over the file. The search stops at repos and skips hidden directories, unless a
hidden directory is configured itself. Entries are named after their directory; names that occur more than once get
their parent directory (`work/api`, `personal/api`), worktrees are named `<repo>/<worktree>`, where `<repo>` is the
name of the repo's entry, e.g. `api/main`, or `personal/api/main` when `api` occurs more than once.

### Layout of New Sessions

New sessions get a single shell unless `windows` describes their layout:

```toml
[[windows]]
name = "Neovim"
panes = ["nvim"]

[[windows]]
name = "Dev"
layout = "main-vertical"
panes = ["", "cargo watch -x test"]
```

Every pane runs its command in the project directory and falls back to a shell when the command exits, `""` starts just
a shell. With several panes, set a `layout`: `even-horizontal`, `even-vertical`, `main-horizontal`, `main-vertical` or
`tiled`. After opening, the first window and its first pane are active.

## Example Tmux Setup

`rost_sessionizer` works from any shell as it is. The following section shows how I set up my environment to work with
this tool. Everything is entirely optional.

### Tmux Keybinds

Keybinds, e.g. in `~/.tmux.conf`:

```tmux
# Used the most, either for switching between existing sessions or to open frequently used ones.
bind-key f new-window "rost_sessionizer open -s frecency || { printf 'Press Enter to close'; read -r dummy; }"
# Used to open sessions for paths not yet in the frecency database, e.g. a new worktree
bind-key C-f new-window "rost_sessionizer open -s all || { printf 'Press Enter to close'; read -r dummy; }"
# Used to kill the current session, mostly after work there is done.
bind-key C-c new-window "rost_sessionizer kill"
# Used to kill all sessions except the default one, mostly to start from a clean slate.
bind-key C-a new-window "rost_sessionizer kill-all"
```

A tmux window created with `new-window` closes as soon as its command exits, so error messages disappear with it. The
`|| { printf 'Press Enter to close'; read -r dummy; }` keeps the window open after an error until Enter is pressed (in
bash or zsh).

Starting every new terminal in the default session, e.g. in `~/.bashrc` or `~/.zshrc`:

```sh
if command -v tmux >/dev/null && [ -z "${TMUX}" ]; then
  rost_sessionizer startup
fi
```

## Debugging

`-v` shows each step a command takes, `-vv` also every tmux command, the fzf call and database details. The output goes
to stderr, so it can be kept while fzf or tmux take over the terminal:

```sh
rost_sessionizer -vv open 2>/tmp/rost_sessionizer.log
```

`RUST_LOG` overrides the level, e.g. `RUST_LOG=rost_sessionizer::utils::tmux=debug` for only the tmux commands.

## License

MIT, see [LICENSE](LICENSE).
