# rost_sessionizer

[![Test](https://github.com/Vaengir-Projects/rost_sessionizer/actions/workflows/test.yml/badge.svg)](https://github.com/Vaengir-Projects/rost_sessionizer/actions/workflows/test.yml)
[![Codecov](https://codecov.io/github/Vaengir-Projects/rost_sessionizer/coverage.svg?branch=main)](https://app.codecov.io/gh/Vaengir-Projects/rost_sessionizer)
[![dependency status](https://deps.rs/repo/github/Vaengir-Projects/rost_sessionizer/status.svg)](https://deps.rs/repo/github/Vaengir-Projects/rost_sessionizer)

Cli-tool which integrates with tmux to manage sessions based on project folders. It is intended to work well with git
worktrees.

- Finds folders, git repositories and worktrees below the configured paths and lets you pick one with fzf.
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
