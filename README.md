# rost_sessionizer

[![Test](https://github.com/Vaengir-Projects/rost_sessionizer/actions/workflows/test.yml/badge.svg)](https://github.com/Vaengir-Projects/rost_sessionizer/actions/workflows/test.yml)
[![Codecov](https://codecov.io/github/Vaengir-Projects/rost_sessionizer/coverage.svg?branch=main)](https://app.codecov.io/gh/Vaengir-Projects/rost_sessionizer)
[![dependency status](https://deps.rs/repo/github/Vaengir-Projects/rost_sessionizer/status.svg)](https://deps.rs/repo/github/Vaengir-Projects/rost_sessionizer)

Cli-tool which integrates with tmux to manage sessions based on project directories. It is intended to work well with
git worktrees.

- Finds directories, git repositories and worktrees below the configured paths and lets you pick one with fzf.
- Remembers what you open and sorts frequently and recently used entries first.
- Works inside tmux (switches the client) and outside of it (attaches).
- Creates new sessions with a configurable layout of windows and panes.

## Requirements

- tmux
- fzf 0.63 or newer, because warnings are shown in the fzf footer
- Rust 1.87 or newer to build it

## Installation

```sh
cargo install --git https://github.com/Vaengir-Projects/rost_sessionizer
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
attaches to it, inside tmux it switches to it. See [tmux Integration](#tmux-integration) for starting it with every
new terminal. <!-- TODO: Check <2026-11-29> -->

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
```

Prints an example config file, see [Configuration](#configuration).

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
