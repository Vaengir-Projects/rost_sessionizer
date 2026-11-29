# WIP:

# rost_sessionizer
Cli-tool which integrates with tmux to manage sessions based on project folders. It is intended to work well with git worktrees.

## Usage

### Open Command

This command is used to open a new or an existing session using fzf.
It takes all existing sessions, the frecency entries and the folders, repos and worktrees below the configured paths
into account. After selecting an entry tmux will either switch to the existing session or create a new session with a
default layout.
Inside tmux it switches to the selected session; outside of tmux it attaches to it, starting a tmux server if none is
running.

### Kill Command

### Kill-All Command

### Startup Command
// Show example usage in bashrc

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

## Requirements

- tmux
- fzf 0.63 or newer, because warnings are shown in the fzf footer

## Installation

### Shell Completions

`rost_sessionizer -G <shell>` prints the completion script for bash, elvish, fish, powershell or zsh to stdout and
tells you on stderr where to put it, for example:

```sh
rost_sessionizer -G bash > ~/.local/share/bash-completion/completions/rost_sessionizer
```

## Configuration

Settings are read from `config.toml` in the config directory:
- Linux: `$XDG_CONFIG_HOME/rost_sessionizer/config.toml`, otherwise `~/.config/rost_sessionizer/config.toml`
- macOS: `~/Library/Application Support/rost_sessionizer/config.toml`

`rost_sessionizer config example` prints an example to start from.

| Setting           | Environment variable              | Default   | Meaning                                                   |
| ----------------- | --------------------------------- | --------- | --------------------------------------------------------- |
| `default_session` | `DEFAULT_SESSION`                 | `Default` | Session that `startup` creates and `kill` switches to     |
| `paths`           | `SESSIONIZER_PATHS`, split by `:` | none      | Folders to search, `~` stands for the home directory      |
| `depth`           | `SESSIONIZER_DEPTH`               | `1`       | Folder levels searched below each path                    |
| `windows`         | -                                 | one shell | Windows and panes of new sessions, see below              |

Environment variables take precedence over the file. The search stops at repos and skips hidden folders, unless a
hidden folder is configured itself. Entries are named after their folder; names that occur more than once get their
parent folder (`work/api`, `personal/api`), worktrees are named `<repo>/<worktree>`.

- This should include possible keybinds and quirks with the program working in combination with tmux
  - For example: using `tmux neww` doesn't show you errors per default.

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

Every pane runs its command in the project folder and falls back to a shell when the command exits, `""` starts just a
shell. With several panes, set a `layout`: `even-horizontal`, `even-vertical`, `main-horizontal`, `main-vertical` or
`tiled`. After opening, the first window and its first pane are active.

### Debugging

`-v` shows each step a command takes, `-vv` also every tmux command, the fzf call and database details. The output goes
to stderr, so it can be kept while fzf or tmux take over the terminal:

```sh
rost_sessionizer -vv open 2>/tmp/rost_sessionizer.log
```

`RUST_LOG` overrides the level, e.g. `RUST_LOG=rost_sessionizer::utils::tmux=debug` for only the tmux commands.
